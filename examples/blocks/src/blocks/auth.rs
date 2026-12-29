use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::{cls, div, span};

pub fn apple_logo() -> ImageSrc {
    ImageSrc::svg_markup(include_str!("../brands/apple.svg"))
}

pub fn google_logo() -> ImageSrc {
    ImageSrc::svg_markup(include_str!("../brands/google.svg"))
}

pub fn meta_logo() -> ImageSrc {
    ImageSrc::svg_markup(include_str!("../brands/meta.svg"))
}

pub fn github_logo() -> ImageSrc {
    ImageSrc::svg_markup(include_str!("../brands/github.svg"))
}

pub fn brand_button(logo: ImageSrc, label: &'static str) -> ui::ButtonElement {
    ui::button(label).outline().icon(Some(logo))
}

pub fn brand_icon_button(logo: ImageSrc, label: &'static str) -> ui::ButtonElement {
    ui::button("")
        .label(None)
        .accessibility_label(Some(label.into()))
        .outline()
        .icon(Some(logo))
}

pub fn acme_link(class: &'static str) -> impl IntoElement {
    nsh_base::link()
        .href("#")
        .app_class(cls(class))
        .child(
            div("flex size-6 items-center justify-center rounded-md bg-primary text-primary-foreground")
                .child(ui::icon(ui::IconName::GalleryVerticalEnd).app_class(cls("size-4"))),
        )
        .child(span("Acme Inc.", "text-base font-medium"))
}

pub fn acme_welcome(question: &'static str, action: &'static str) -> View {
    div("flex flex-col items-center gap-2 text-center")
        .child(
            nsh_base::link()
                .href("#")
                .accessibility_label(Some("Acme Inc.".into()))
                .app_class(cls("flex flex-col items-center gap-2 font-medium"))
                .child(
                    div("flex size-8 items-center justify-center rounded-md")
                        .child(ui::icon(ui::IconName::GalleryVerticalEnd).app_class(cls("size-6"))),
                ),
        )
        .child(span("Welcome to Acme Inc.", "text-xl font-bold"))
        .child(account_prompt(question, action))
}

pub fn heading(title: &'static str, subtitle: &'static str, class: &'static str, subtitle_class: &'static str) -> View {
    div(class)
        .child(span(title, "text-2xl font-bold"))
        .child(span(subtitle, subtitle_class))
}

fn link_span(label: &'static str) -> Text {
    span(label, ui::FIELD_DESCRIPTION_LINK)
}

pub fn account_prompt(question: &'static str, action: &'static str) -> ui::FieldDescriptionElement {
    ui::field_description(format!("{question} "))
        .app_class(cls("text-center"))
        .child(link_span(action))
}

pub fn terms() -> ui::FieldDescriptionElement {
    ui::field_description("By clicking continue, you agree to our ")
        .app_class(cls("px-6 text-center"))
        .child(link_span("Terms of Service"))
        .child(text(" and "))
        .child(link_span("Privacy Policy"))
        .child(text("."))
}

pub fn name_field() -> ui::FieldElement {
    ui::field()
        .child(ui::field_label("Full Name"))
        .child(ui::input().placeholder("John Doe"))
}

pub fn email_field() -> ui::FieldElement {
    ui::field()
        .child(ui::field_label("Email"))
        .child(ui::input().r#type(ui::InputType::Email).placeholder("m@example.com"))
}

pub fn contact_email_field() -> ui::FieldElement {
    email_field().child(ui::field_description(
        "We'll use this to contact you. We will not share your email with anyone else.",
    ))
}

pub fn password_field(label: &'static str) -> ui::FieldElement {
    ui::field()
        .child(ui::field_label(label))
        .child(ui::input().r#type(ui::InputType::Password))
}

pub fn current_password_field(link_class: &'static str) -> ui::FieldElement {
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

pub fn password_pair_field() -> ui::FieldElement {
    ui::field()
        .child(
            ui::field()
                .app_class(cls("grid grid-cols-2 gap-4"))
                .child(password_field("Password"))
                .child(password_field("Confirm Password")),
        )
        .child(ui::field_description("Must be at least 8 characters long."))
}

pub fn separator_on_card(label: &'static str) -> ui::FieldSeparatorElement {
    ui::field_separator().label(Some(label.into())).label_class(cls("bg-card"))
}

fn photo() -> impl IntoElement {
    image(ImageSrc::svg_markup(include_str!("../placeholder.svg")))
        .label("Image")
        .app_class(cls(
            "absolute inset-0 h-full w-full object-cover dark:brightness-20 dark:grayscale",
        ))
}

fn scrolled(page: View) -> View {
    view().flex_1().child(scroll().flex_1().child(page))
}

pub fn centered_page(form: impl IntoElement) -> View {
    scrolled(
        div("flex min-h-svh w-full items-center justify-center p-6 md:p-10")
            .child(div("w-full max-w-sm").child(form)),
    )
}

pub fn beside_photo_page(form: impl IntoElement) -> View {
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

pub fn under_logo_page(form: impl IntoElement) -> View {
    scrolled(
        div("flex min-h-svh w-full flex-col items-center justify-center gap-6 bg-muted p-6 md:p-10").child(
            div("flex w-full max-w-sm flex-col gap-6")
                .child(acme_link("flex items-center gap-2 self-center font-medium"))
                .child(form),
        ),
    )
}

pub fn photo_card_page(form: impl IntoElement) -> View {
    scrolled(
        div("flex min-h-svh w-full flex-col items-center justify-center bg-muted p-6 md:p-10").child(
            div("w-full max-w-sm md:max-w-4xl").child(
                div("flex flex-col gap-6")
                    .child(
                        ui::card().app_class(cls("overflow-hidden p-0")).child(
                            ui::card_content()
                                .app_class(cls("grid p-0 md:grid-cols-2"))
                                .child(div("p-6 md:p-8").child(form))
                                .child(div("relative hidden bg-muted md:block").child(photo())),
                        ),
                    )
                    .child(terms()),
            ),
        ),
    )
}

pub fn plain_page(form: impl IntoElement) -> View {
    scrolled(
        div("flex min-h-svh w-full flex-col items-center justify-center gap-6 bg-background p-6 md:p-10").child(
            div("w-full max-w-sm").child(div("flex flex-col gap-6").child(form).child(terms())),
        ),
    )
}

pub fn centered_card(title: &'static str, description: &'static str, form: impl IntoElement) -> View {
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
