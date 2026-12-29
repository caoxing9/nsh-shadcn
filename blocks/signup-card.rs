use nsh_core::prelude::*;
use nsh_shadcn as ui;

pub fn page() -> View {
    centered_page(signup_form())
}

fn signup_form() -> ui::CardElement {
    ui::card()
        .child(
            ui::card_header()
                .child(ui::card_title("Create an account"))
                .child(ui::card_description("Enter your information below to create your account")),
        )
        .child(
            ui::card_content().child(
                ui::field_group()
                    .child(name_field())
                    .child(contact_email_field())
                    .child(
                        password_field("Password")
                            .child(ui::field_description("Must be at least 8 characters long.")),
                    )
                    .child(
                        password_field("Confirm Password")
                            .child(ui::field_description("Please confirm your password.")),
                    )
                    .child(
                        ui::field_group().child(
                            ui::field()
                                .child(ui::button("Create Account"))
                                .child(ui::button("Sign up with Google").outline())
                                .child(account_prompt("Already have an account?", "Sign in")),
                        ),
                    ),
            ),
        )
}

fn link_span(label: &'static str) -> Text {
    span(label, ui::FIELD_DESCRIPTION_LINK)
}

fn account_prompt(question: &'static str, action: &'static str) -> ui::FieldDescriptionElement {
    ui::field_description(format!("{question} "))
        .app_class(cls("text-center"))
        .child(link_span(action))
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

fn contact_email_field() -> ui::FieldElement {
    email_field().child(ui::field_description(
        "We'll use this to contact you. We will not share your email with anyone else.",
    ))
}

fn password_field(label: &'static str) -> ui::FieldElement {
    ui::field()
        .child(ui::field_label(label))
        .child(ui::input().r#type(ui::InputType::Password))
}

fn scrolled(page: View) -> View {
    view().flex_1().child(scroll().flex_1().child(page))
}

fn centered_page(form: impl IntoElement) -> View {
    scrolled(
        div("flex min-h-svh w-full items-center justify-center p-6 md:p-10")
            .child(div("w-full max-w-sm").child(form)),
    )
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
