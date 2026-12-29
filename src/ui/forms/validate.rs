//! Checks of a text, for a [`Form`](crate::Form)'s rules or on their own:
//! each gives `message` when the text fails it. All but [`required`] let an
//! empty text pass, as HTML's constraints do, so a field left out is
//! [`required`]'s to refuse.
//!
//! TSX has them as one function, which a
//! [`FieldError`](crate::FieldError) takes the result of:
//! `validate(email(), { required: "Enter your email.", email: "Enter a valid email." })`.

use nsh_core::prelude::*;

fn unless(passes: bool, message: impl Into<SharedString>) -> Option<SharedString> {
    (!passes).then(|| message.into())
}

/// Something other than white space.
pub fn required(value: &str, message: impl Into<SharedString>) -> Option<SharedString> {
    unless(!value.trim().is_empty(), message)
}

/// At least `length` characters.
pub fn min_length(value: &str, length: usize, message: impl Into<SharedString>) -> Option<SharedString> {
    unless(value.is_empty() || value.chars().count() >= length, message)
}

/// At most `length` characters.
pub fn max_length(value: &str, length: usize, message: impl Into<SharedString>) -> Option<SharedString> {
    unless(value.chars().count() <= length, message)
}

/// An email address: the ones HTML's `type="email"` takes whose domain has
/// a dot (`max@example.com`).
pub fn email(value: &str, message: impl Into<SharedString>) -> Option<SharedString> {
    unless(value.is_empty() || is_email(value), message)
}

fn is_email(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    let label = |label: &str| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    !local.is_empty()
        && local.chars().all(|c| c.is_ascii_alphanumeric() || ".!#$%&'*+/=?^_`{|}~-".contains(c))
        && domain.contains('.')
        && domain.split('.').all(label)
}

/// A length and what to say of a text that is not of it.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct LengthRule {
    /// In characters.
    pub length: u32,
    /// The error.
    pub message: SharedString,
}

/// The checks TSX's `validate` makes: a rule left out is not checked.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ValidateRules {
    /// The error of an empty text.
    #[prop(skip_none)]
    pub required: Option<SharedString>,
    /// The error of a text that is no email address.
    #[prop(skip_none)]
    pub email: Option<SharedString>,
    /// The fewest characters.
    #[prop(skip_none)]
    pub min_length: Option<LengthRule>,
    /// The most characters.
    #[prop(skip_none)]
    pub max_length: Option<LengthRule>,
}

fn check(value: &str, rules: ValidateRules) -> Vec<String> {
    let found = [
        rules.required.and_then(|message| required(value, message)),
        rules.email.and_then(|message| email(value, message)),
        rules.min_length.and_then(|r| min_length(value, r.length as usize, r.message)),
        rules.max_length.and_then(|r| max_length(value, r.length as usize, r.message)),
    ];
    found.into_iter().flatten().map(|error| error.to_string()).collect()
}

/// TSX's `validate`.
#[module]
pub struct Validate;

#[module(flat)]
impl Validate {
    /// The errors of `value`, for a `FieldError`: the messages of the rules
    /// it fails, none when it passes them all.
    pub fn validate(value: String, rules: ValidateRules) -> Vec<String> {
        check(&value, rules)
    }
}

pub(crate) fn register_modules(registry: &mut Registry) {
    registry.module::<Validate>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_required_refuses_an_empty_text() {
        assert_eq!(required(" ", "Enter it."), Some("Enter it.".into()));
        assert_eq!(email("", "Wrong."), None);
        assert_eq!(min_length("", 8, "Short."), None);
    }

    #[test]
    fn lengths_count_characters() {
        assert_eq!(min_length("密码密码", 4, "Short."), None);
        assert!(min_length("密码", 4, "Short.").is_some());
        assert!(max_length("12345", 4, "Long.").is_some());
    }

    #[test]
    fn email_addresses() {
        for good in ["max@example.com", "max.leiter+ui@mail.example.co"] {
            assert!(is_email(good), "{good}");
        }
        for bad in ["max", "max@", "@example.com", "max@example", "max@-a.com", "a b@example.com", "max@example..com"] {
            assert!(!is_email(bad), "{bad}");
        }
    }

    #[test]
    fn the_rules_of_tsx_give_every_error() {
        let rules = ValidateRules {
            email: Some("Not an email.".into()),
            min_length: Some(LengthRule { length: 8, message: "Too short.".into() }),
            ..ValidateRules::default()
        };
        assert_eq!(check("max", rules.clone()), ["Not an email.", "Too short."]);
        assert!(check("max@example.com", rules).is_empty());
    }
}
