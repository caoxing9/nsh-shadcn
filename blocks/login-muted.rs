use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;
use nsh_shadcn as ui;

pub fn page() -> View {
    under_logo_page(centered_card(
        "Welcome back",
        "Login with your Apple or Google account",
        login_form(),
    ))
}

fn login_form() -> ui::FieldGroupElement {
    ui::field_group()
        .child(
            ui::field()
                .child(brand_button(apple_logo(), "Login with Apple"))
                .child(brand_button(google_logo(), "Login with Google")),
        )
        .child(separator_on_card("Or continue with"))
        .child(email_field())
        .child(current_password_field("ml-auto text-sm underline-offset-4 hover:underline"))
        .child(
            ui::field()
                .child(ui::button("Login"))
                .child(account_prompt("Don't have an account?", "Sign up")),
        )
}

fn apple_logo() -> ImageSrc {
    ImageSrc::svg_markup(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701" fill="currentColor"/></svg>"##)
}

fn google_logo() -> ImageSrc {
    ImageSrc::svg_markup(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12.48 10.92v3.28h7.84c-.24 1.84-.853 3.187-1.787 4.133-1.147 1.147-2.933 2.4-6.053 2.4-4.827 0-8.6-3.893-8.6-8.72s3.773-8.72 8.6-8.72c2.6 0 4.507 1.027 5.907 2.347l2.307-2.307C18.747 1.44 16.133 0 12.48 0 5.867 0 .307 5.387.307 12s5.56 12 12.173 12c3.573 0 6.267-1.173 8.373-3.36 2.16-2.16 2.84-5.213 2.84-7.667 0-.76-.053-1.467-.173-2.053H12.48z" fill="currentColor"/></svg>"##)
}

fn brand_button(logo: ImageSrc, label: &'static str) -> ui::ButtonElement {
    ui::button(label).outline().icon(Some(logo))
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

fn email_field() -> ui::FieldElement {
    ui::field()
        .child(ui::field_label("Email"))
        .child(ui::input().r#type(ui::InputType::Email).placeholder("m@example.com"))
}

fn current_password_field(link_class: &'static str) -> ui::FieldElement {
    ui::field()
        .child(
            div("flex items-center")
                .child(ui::field_label("Password").app_class(cls("w-fit")))
                .child(
                    nsh_base::link()
                        .href("#")
                        .app_class(cls(link_class))
                        .child(text("Forgot your password?")),
                ),
        )
        .child(ui::input().r#type(ui::InputType::Password))
}

fn separator_on_card(label: &'static str) -> ui::FieldSeparatorElement {
    ui::field_separator().label(Some(label.into())).label_class(cls("bg-card"))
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
