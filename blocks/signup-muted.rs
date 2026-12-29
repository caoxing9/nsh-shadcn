use nsh_core::prelude::*;
use nsh_shadcn as ui;

pub fn page() -> View {
    under_logo_page(centered_card(
        "Create your account",
        "Enter your email below to create your account",
        signup_form(),
    ))
}

fn signup_form() -> ui::FieldGroupElement {
    ui::field_group()
        .child(name_field())
        .child(email_field())
        .child(password_pair_field())
        .child(
            ui::field()
                .child(ui::button("Create Account"))
                .child(account_prompt("Already have an account?", "Sign in")),
        )
}

fn acme_link(class: &'static str) -> impl IntoElement {
    nsh_base::link()
        .href("#")
        .app_class(cls(class))
        .child(
            div("flex size-6 items-center justify-center rounded-md bg-primary text-primary-foreground")
                .child(ui::icon(ui::IconName::GalleryVerticalEnd).app_class(cls("size-4"))),
        )
        .child(span("Acme Inc.", "text-base font-medium"))
}

fn link_span(label: &'static str) -> Text {
    span(label, ui::FIELD_DESCRIPTION_LINK)
}

fn account_prompt(question: &'static str, action: &'static str) -> ui::FieldDescriptionElement {
    ui::field_description(format!("{question} "))
        .app_class(cls("text-center"))
        .child(link_span(action))
}

fn terms() -> ui::FieldDescriptionElement {
    ui::field_description("By clicking continue, you agree to our ")
        .app_class(cls("px-6 text-center"))
        .child(link_span("Terms of Service"))
        .child(text(" and "))
        .child(link_span("Privacy Policy"))
        .child(text("."))
}

fn name_field() -> ui::FieldElement {
    ui::field()
        .child(ui::field_label("Full Name"))
        .child(ui::input().placeholder("John Doe"))
}

fn email_field() -> ui::FieldElement {
    ui::field()
        .child(ui::field_label("Email"))
        .child(ui::input().r#type(ui::InputType::Email).placeholder("m@example.com"))
}

fn password_field(label: &'static str) -> ui::FieldElement {
    ui::field()
        .child(ui::field_label(label))
        .child(ui::input().r#type(ui::InputType::Password))
}

fn password_pair_field() -> ui::FieldElement {
    ui::field()
        .child(
            ui::field()
                .app_class(cls("grid grid-cols-2 gap-4"))
                .child(password_field("Password"))
                .child(password_field("Confirm Password")),
        )
        .child(ui::field_description("Must be at least 8 characters long."))
}

fn scrolled(page: View) -> View {
    view().flex_1().child(scroll().flex_1().child(page))
}

fn under_logo_page(form: impl IntoElement) -> View {
    scrolled(
        div("flex min-h-svh w-full flex-col items-center justify-center gap-6 bg-muted p-6 md:p-10").child(
            div("flex w-full max-w-sm flex-col gap-6")
                .child(acme_link("flex items-center gap-2 self-center font-medium"))
                .child(form),
        ),
    )
}

fn centered_card(title: &'static str, description: &'static str, form: impl IntoElement) -> View {
    div("flex flex-col gap-6")
        .child(
            ui::card()
                .child(
                    ui::card_header()
                        .app_class(cls("text-center"))
                        .child(ui::card_title(title).app_class(cls("text-xl leading-7")))
                        .child(ui::card_description(description)),
                )
                .child(ui::card_content().child(form)),
        )
        .child(terms())
}

fn cls(class: &'static str) -> Option<SharedString> {
    Some(SharedString::from(class))
}

fn div(class: &'static str) -> View {
    view().app_class(cls(class))
}

fn span(content: impl IntoReactive<SharedString>, class: &'static str) -> Text {
    text(content).app_class(cls(class))
}
