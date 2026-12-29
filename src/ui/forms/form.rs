//! [`Form`]: the values of a form and what is wrong with them, for the
//! [`Field`](super::Field)s that show them. shadcn leaves it to
//! react-hook-form; this is the part of it a native form needs, without a
//! look and without a macro: the values are a struct of the app's own, the
//! rules closures over it, the fields known by name.
//!
//! ```ignore
//! use nsh_shadcn::{self as ui, ValidateOn, validate};
//!
//! #[derive(Clone, Default, PartialEq)]
//! struct SignUp { email: SharedString, password: SharedString, repeat: SharedString }
//!
//! let form = ui::use_form(SignUp::default())
//!     .validate_on(ValidateOn::Blur)
//!     .rule("email", |v| validate::required(&v.email, "Enter your email."))
//!     .rule("email", |v| validate::email(&v.email, "Enter a valid email."))
//!     .rule("password", |v| validate::min_length(&v.password, 8, "At least 8 characters."))
//!     .rule("repeat", |v| (v.repeat != v.password).then(|| "The passwords differ.".into()));
//!
//! ui::field()
//!     .invalid(move || form.invalid("email"))
//!     .child(ui::field_label("Email"))
//!     .child(
//!         ui::input()
//!             .value(move || Some(form.with(|v| v.email.clone())))
//!             .invalid(move || form.invalid("email"))
//!             .on_change(move |text: &SharedString| form.set("email", |v| v.email = text.clone()))
//!             .on_blur(move || form.blur("email")),
//!     )
//!     .child(form.field_error("email"));
//!
//! ui::button("Sign up").on_press(move || {
//!     form.submit(|v| sign_up(v));
//! });
//! ```
//!
//! - A field shows nothing until it is checked: when the form is submitted,
//!   and before that as [`ValidateOn`] says. Once checked its errors follow
//!   the values (react-hook-form's `reValidateMode: "onChange"`).
//! - Every rule reads all the values, so one field's can depend on another's.

use std::rc::Rc;

use nsh_core::prelude::*;

type Rule<T> = Rc<dyn Fn(&T) -> Option<SharedString>>;

/// When a field is first checked, before the form is submitted
/// (react-hook-form's `mode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValidateOn {
    /// Not before it is submitted (`onSubmit`).
    #[default]
    Submit,
    /// When the field loses the focus (`onTouched`).
    Blur,
    /// When its value changes (`onChange`).
    Change,
}

#[derive(Clone, Default, PartialEq)]
struct Checked {
    every: bool,
    fields: Vec<&'static str>,
}

impl Checked {
    fn holds(&self, field: &str) -> bool {
        self.every || self.fields.contains(&field)
    }
}

/// A form's values, rules and errors. A handle, as a signal is: copy it into
/// the closures that need it. [`use_form`] makes one.
pub struct Form<T: 'static> {
    initial: Stored<T>,
    values: Signal<T>,
    rules: Stored<Vec<(&'static str, Rule<T>)>>,
    validate_on: Stored<ValidateOn>,
    checked: Signal<Checked>,
    given: Signal<Vec<(&'static str, SharedString)>>,
}

impl<T: 'static> Clone for Form<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Form<T> {}

/// A form starting at `initial`; call it in a component, as `signal`.
pub fn use_form<T: Clone + PartialEq + 'static>(initial: T) -> Form<T> {
    Form {
        initial: stored(initial.clone()),
        values: signal(initial),
        rules: stored(Vec::new()),
        validate_on: stored(ValidateOn::default()),
        checked: signal(Checked::default()),
        given: signal(Vec::new()),
    }
}

impl<T: Clone + PartialEq + 'static> Form<T> {
    /// Checks `field` with `rule`: what is wrong, if something is. A field
    /// takes any number of rules and shows the errors of all.
    pub fn rule(self, field: &'static str, rule: impl Fn(&T) -> Option<SharedString> + 'static) -> Self {
        self.rules.with(|rules| rules.push((field, Rc::new(rule))));
        self
    }

    /// When a field is first checked ([`ValidateOn::Submit`] without it).
    pub fn validate_on(self, when: ValidateOn) -> Self {
        self.validate_on.replace(when);
        self
    }

    /// Reads the values, and follows them: `form.with(|v| v.email.clone())`.
    pub fn with<R>(self, read: impl FnOnce(&T) -> R) -> R {
        self.values.with(read)
    }

    /// Changes the value of `field`: `form.set("email", |v| v.email = text)`.
    /// An error the app gave it with [`set_error`](Self::set_error) goes.
    pub fn set(self, field: &'static str, change: impl FnOnce(&mut T)) {
        self.values.update(change);
        if self.given.with_untracked(|given| given.iter().any(|(name, _)| *name == field)) {
            self.given.update(|given| given.retain(|(name, _)| *name != field));
        }
        self.check_on(ValidateOn::Change, field);
    }

    /// `field` lost the focus: an input's `on_blur`.
    pub fn blur(self, field: &'static str) {
        self.check_on(ValidateOn::Blur, field);
    }

    fn check_on(self, when: ValidateOn, field: &'static str) {
        let checked = self.checked.with_untracked(|checked| checked.holds(field));
        if !checked && self.validate_on.get() == when {
            self.checked.update(|checked| checked.fields.push(field));
        }
    }

    fn broken(self, field: Option<&str>) -> Vec<(&'static str, SharedString)> {
        let rules = self.rules.get();
        self.values.with(|values| {
            rules
                .iter()
                .filter(|(name, _)| field.is_none_or(|field| *name == field))
                .filter_map(|(name, rule)| Some((*name, rule(values)?)))
                .collect()
        })
    }

    /// The [`FieldError`](super::FieldError) of `field`, mounted while
    /// [`errors`](Self::errors) has something to say.
    pub fn field_error(self, field: &'static str) -> impl IntoElement {
        when(
            move || self.invalid(field),
            move || super::field::field_error().errors(move || self.errors(field)),
        )
    }

    /// What is wrong with `field`, for its [`FieldError`](super::FieldError);
    /// nothing until it is checked.
    pub fn errors(self, field: &str) -> Vec<SharedString> {
        let given = self.given.get().into_iter().filter(|(name, _)| *name == field);
        let broken = if self.checked.with(|checked| checked.holds(field)) {
            self.broken(Some(field))
        } else {
            Vec::new()
        };
        broken.into_iter().chain(given).map(|(_, error)| error).collect()
    }

    /// Whether [`errors`](Self::errors) has any, for the `invalid` of the
    /// field and its control.
    pub fn invalid(self, field: &str) -> bool {
        !self.errors(field).is_empty()
    }

    /// Whether every rule holds, shown or not: for a submit button that is
    /// disabled until then.
    pub fn is_valid(self) -> bool {
        self.broken(None).is_empty()
    }

    /// Gives `field` an error no rule can find (the server's "This email is
    /// taken."), until its value changes.
    pub fn set_error(self, field: &'static str, error: impl Into<SharedString>) {
        let error = error.into();
        self.given.update(|given| given.push((field, error)));
    }

    /// Checks every field, and calls `save` with the values when every rule
    /// holds; otherwise the fields show their errors. Whether it called it.
    pub fn submit(self, save: impl FnOnce(&T)) -> bool {
        self.checked.update(|checked| checked.every = true);
        self.given.set(Vec::new());
        let valid = untracked(|| self.is_valid());
        if valid {
            save(&self.values.get_untracked());
        }
        valid
    }

    /// The first field with an error, in the order of the rules: the one to
    /// focus after a [`submit`](Self::submit) that failed.
    pub fn first_invalid(self) -> Option<&'static str> {
        self.broken(None).first().map(|(name, _)| *name)
    }

    /// The initial values, and no field checked.
    pub fn reset(self) {
        self.values.set(self.initial.get());
        self.checked.set(Checked::default());
        self.given.set(Vec::new());
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::sync::Mutex;

    use nsh_testing::{Headless, windowed_root};

    use super::*;
    use crate::ui::forms::validate;

    #[derive(Clone, Default, PartialEq)]
    struct SignUp {
        email: SharedString,
        password: SharedString,
        repeat: SharedString,
    }

    fn sign_up() -> Form<SignUp> {
        use_form(SignUp::default())
            .rule("email", |v| validate::required(&v.email, "Enter your email."))
            .rule("email", |v| validate::email(&v.email, "Enter a valid email."))
            .rule("password", |v| validate::min_length(&v.password, 8, "At least 8 characters."))
            .rule("repeat", |v| (v.repeat != v.password).then(|| "The passwords differ.".into()))
    }

    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    static BODY: Mutex<Option<fn()>> = Mutex::new(None);

    #[component]
    fn Host() -> impl IntoElement {
        let body = BODY.lock().unwrap().take().expect("a body");
        untracked(body);
        text("passed")
    }

    fn in_a_component(body: fn()) {
        let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        *BODY.lock().unwrap() = Some(body);
        let mut app = Headless::start(nsh_engine::EngineConfig::new(windowed_root::<Host>())).unwrap();
        app.wait_for("passed").unwrap();
    }

    #[test]
    fn shows_nothing_before_a_submit_and_follows_the_values_after() {
        in_a_component(|| {
            let form = sign_up();
            form.set("email", |v| v.email = "max@".into());
            form.blur("email");
            assert!(form.errors("email").is_empty() && !form.is_valid());
            assert!(!form.submit(|_| panic!("the values are not valid")));
            assert_eq!(form.errors("email"), ["Enter a valid email."]);
            assert_eq!(form.first_invalid(), Some("email"));
            form.set("email", |v| v.email = "max@example.com".into());
            assert!(!form.invalid("email"));
        });
    }

    #[test]
    fn a_field_can_be_checked_on_blur_or_change() {
        in_a_component(|| {
            let form = sign_up().validate_on(ValidateOn::Blur);
            form.set("password", |v| v.password = "short".into());
            assert!(!form.invalid("password"));
            form.blur("password");
            assert!(form.invalid("password") && !form.invalid("email"));

            let form = sign_up().validate_on(ValidateOn::Change);
            form.blur("password");
            assert!(!form.invalid("password"));
            form.set("password", |v| v.password = "short".into());
            assert!(form.invalid("password"));
        });
    }

    #[test]
    fn a_rule_reads_the_other_fields() {
        in_a_component(|| {
            let form = sign_up();
            form.submit(|_| ());
            form.set("password", |v| v.password = "correct horse".into());
            assert_eq!(form.errors("repeat"), ["The passwords differ."]);
            form.set("repeat", |v| v.repeat = "correct horse".into());
            assert!(!form.invalid("repeat"));
        });
    }

    #[test]
    fn a_given_error_goes_with_the_next_change() {
        in_a_component(|| {
            let form = sign_up();
            form.set_error("email", "This email is taken.");
            assert_eq!(form.errors("email"), ["This email is taken."]);
            form.set("password", |v| v.password = "correct horse".into());
            assert!(form.invalid("email"));
            form.set("email", |v| v.email = "max@example.com".into());
            assert!(!form.invalid("email"));
        });
    }

    #[test]
    fn submits_valid_values_and_resets() {
        in_a_component(|| {
            let form = sign_up();
            form.set("email", |v| v.email = "max@example.com".into());
            form.set("password", |v| {
                v.password = "correct horse".into();
                v.repeat = "correct horse".into();
            });
            let saved = Cell::new(false);
            assert!(form.submit(|v| saved.set(v.email == "max@example.com")));
            assert!(saved.get());
            form.reset();
            assert!(form.with(|v| v.email.is_empty()) && !form.invalid("email"));
        });
    }
}
