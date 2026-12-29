use nsh_core::prelude::*;
use nsh_shadcn as ui;

pub fn page() -> View {
    div("flex min-h-svh w-full items-center justify-center p-6 md:p-10")
        .child(div("w-full max-w-sm").child(login_form()))
}

fn login_form() -> View {
    div("flex flex-col gap-6").child(
        ui::card()
            .child(
                ui::card_header()
                    .child(ui::card_title("Login to your account"))
                    .child(ui::card_description("Enter your email below to login to your account")),
            )
            .child(
                ui::card_content().child(
                    view().child(
                        ui::field_group()
                            .child(
                                ui::field().child(ui::field_label("Email")).child(
                                    ui::input()
                                        .r#type(ui::InputType::Email)
                                        .placeholder("m@example.com"),
                                ),
                            )
                            .child(
                                ui::field()
                                    .child(
                                        div("flex items-center")
                                            .child(ui::field_label("Password").app_class(cls("w-fit")))
                                            .child(
                                                nsh_base::link()
                                                    .href("#")
                                                    .app_class(cls(
                                                        "ml-auto inline-block text-sm underline-offset-4 hover:underline",
                                                    ))
                                                    .child(text("Forgot your password?")),
                                            ),
                                    )
                                    .child(ui::input().r#type(ui::InputType::Password)),
                            )
                            .child(
                                ui::field()
                                    .child(ui::button("Login"))
                                    .child(ui::button("Login with Google").outline())
                                    .child(
                                        ui::field_description("Don't have an account? ")
                                            .app_class(cls("text-center"))
                                            .child(text("Sign up").app_class(cls(ui::FIELD_DESCRIPTION_LINK))),
                                    ),
                            ),
                    ),
                ),
            ),
    )
}

fn cls(class: &'static str) -> Option<SharedString> {
    Some(SharedString::from(class))
}

fn div(class: &'static str) -> View {
    view().app_class(cls(class))
}
