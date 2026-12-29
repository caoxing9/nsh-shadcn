use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;
use nsh_shadcn as ui;

pub fn page() -> View {
    beside_photo_page(signup_form())
}

fn signup_form() -> ui::FieldGroupElement {
    ui::field_group()
        .child(heading(
            "Create your account",
            "Fill in the form below to create your account",
            "flex flex-col items-center gap-1 text-center",
            "text-sm text-balance text-muted-foreground",
        ))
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
        .child(ui::field().child(ui::button("Create Account")))
        .child(ui::field_separator().label(Some("Or continue with".into())))
        .child(
            ui::field()
                .child(brand_button(github_logo(), "Sign up with GitHub"))
                .child(account_prompt("Already have an account?", "Sign in")),
        )
}

fn github_logo() -> ImageSrc {
    ImageSrc::svg_markup(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12" fill="currentColor"/></svg>"##)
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

fn heading(title: &'static str, subtitle: &'static str, class: &'static str, subtitle_class: &'static str) -> View {
    div(class)
        .child(span(title, "text-2xl font-bold"))
        .child(span(subtitle, subtitle_class))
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

fn photo() -> impl IntoElement {
    image(ImageSrc::svg_markup(r##"<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="1200" fill="none"><rect width="1200" height="1200" fill="#EAEAEA" rx="3"/><g opacity=".5"><g opacity=".5"><path fill="#FAFAFA" d="M600.709 736.5c-75.454 0-136.621-61.167-136.621-136.62 0-75.454 61.167-136.621 136.621-136.621 75.453 0 136.62 61.167 136.62 136.621 0 75.453-61.167 136.62-136.62 136.62Z"/><path stroke="#C9C9C9" stroke-width="2.418" d="M600.709 736.5c-75.454 0-136.621-61.167-136.621-136.62 0-75.454 61.167-136.621 136.621-136.621 75.453 0 136.62 61.167 136.62 136.621 0 75.453-61.167 136.62-136.62 136.62Z"/></g><path stroke="url(#a)" stroke-width="2.418" d="M0-1.209h553.581" transform="scale(1 -1) rotate(45 1163.11 91.165)"/><path stroke="url(#b)" stroke-width="2.418" d="M404.846 598.671h391.726"/><path stroke="url(#c)" stroke-width="2.418" d="M599.5 795.742V404.017"/><path stroke="url(#d)" stroke-width="2.418" d="m795.717 796.597-391.441-391.44"/><path fill="#fff" d="M600.709 656.704c-31.384 0-56.825-25.441-56.825-56.824 0-31.384 25.441-56.825 56.825-56.825 31.383 0 56.824 25.441 56.824 56.825 0 31.383-25.441 56.824-56.824 56.824Z"/><g clip-path="url(#e)"><path fill="#666" fill-rule="evenodd" d="M616.426 586.58h-31.434v16.176l3.553-3.554.531-.531h9.068l.074-.074 8.463-8.463h2.565l7.18 7.181V586.58Zm-15.715 14.654 3.698 3.699 1.283 1.282-2.565 2.565-1.282-1.283-5.2-5.199h-6.066l-5.514 5.514-.073.073v2.876a2.418 2.418 0 0 0 2.418 2.418h26.598a2.418 2.418 0 0 0 2.418-2.418v-8.317l-8.463-8.463-7.181 7.181-.071.072Zm-19.347 5.442v4.085a6.045 6.045 0 0 0 6.046 6.045h26.598a6.044 6.044 0 0 0 6.045-6.045v-7.108l1.356-1.355-1.282-1.283-.074-.073v-17.989h-38.689v23.43l-.146.146.146.147Z" clip-rule="evenodd"/></g><path stroke="#C9C9C9" stroke-width="2.418" d="M600.709 656.704c-31.384 0-56.825-25.441-56.825-56.824 0-31.384 25.441-56.825 56.825-56.825 31.383 0 56.824 25.441 56.824 56.825 0 31.383-25.441 56.824-56.824 56.824Z"/></g><defs><linearGradient id="a" x1="554.061" x2="-.48" y1=".083" y2=".087" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><linearGradient id="b" x1="796.912" x2="404.507" y1="599.963" y2="599.965" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><linearGradient id="c" x1="600.792" x2="600.794" y1="403.677" y2="796.082" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><linearGradient id="d" x1="404.85" x2="796.972" y1="403.903" y2="796.02" gradientUnits="userSpaceOnUse"><stop stop-color="#C9C9C9" stop-opacity="0"/><stop offset=".208" stop-color="#C9C9C9"/><stop offset=".792" stop-color="#C9C9C9"/><stop offset="1" stop-color="#C9C9C9" stop-opacity="0"/></linearGradient><clipPath id="e"><path fill="#fff" d="M581.364 580.535h38.689v38.689h-38.689z"/></clipPath></defs></svg>"##))
        .label("Image")
        .app_class(cls(
            "absolute inset-0 h-full w-full object-cover dark:brightness-20 dark:grayscale",
        ))
}

fn scrolled(page: View) -> View {
    view().flex_1().child(scroll().flex_1().child(page))
}

fn beside_photo_page(form: impl IntoElement) -> View {
    scrolled(
        div("grid min-h-svh w-full lg:grid-cols-2")
            .child(
                div("flex flex-col gap-4 p-6 md:p-10")
                    .child(
                        div("flex justify-center gap-2 md:justify-start")
                            .child(acme_link("flex items-center gap-2 font-medium")),
                    )
                    .child(
                        div("flex flex-1 items-center justify-center")
                            .child(div("w-full max-w-xs").child(form)),
                    ),
            )
            .child(div("relative hidden bg-muted lg:block").child(photo())),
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
