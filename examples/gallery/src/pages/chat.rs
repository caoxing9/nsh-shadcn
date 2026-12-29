use nsh_core::prelude::*;
use nsh_shadcn::{self as ui, IconName};

use super::Page;

pub fn pages() -> Vec<Page> {
    vec![
        Page { id: "message", title: "Message", body: message },
        Page { id: "message-scroller", title: "Message Scroller", body: message_scroller },
        Page { id: "bubble", title: "Bubble", body: bubble },
        Page { id: "attachment", title: "Attachment", body: attachment },
        Page { id: "marker", title: "Marker", body: marker },
        Page { id: "trace", title: "Trace", body: trace },
        Page { id: "code-block", title: "Code Block", body: code_block },
        Page { id: "markdown", title: "Markdown", body: markdown },
        Page { id: "questionnaire", title: "Questionnaire", body: questionnaire },
        Page { id: "direction", title: "Direction", body: direction },
    ]
}

fn columns(left: View, right: View) -> View {
    view().flex_row().gap_12().items_start().child(left).child(right)
}

fn column(gap: f32) -> View {
    view().w(px(384.0)).gap(px(gap))
}

fn note(s: &'static str) -> Text {
    text(s).text_sm().text_color(move || nsh_base::theme().muted_foreground)
}

fn avatar(fallback: &'static str) -> View {
    view()
        .app_class(Some(SharedString::from(
            "relative flex size-8 shrink-0 overflow-hidden rounded-full select-none",
        )))
        .child(
            view()
                .app_class(Some(SharedString::from(
                    "flex size-full items-center justify-center rounded-full bg-muted text-sm text-muted-foreground",
                )))
                .child(text(fallback)),
        )
}

pub const PHOTO: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='96' height='96' viewBox='0 0 96 96'%3E\
%3Cdefs%3E%3ClinearGradient id='s' x1='0' y1='0' x2='0' y2='1'%3E%3Cstop offset='0' stop-color='%2393c5fd'/%3E\
%3Cstop offset='1' stop-color='%23e0f2fe'/%3E%3C/linearGradient%3E%3C/defs%3E\
%3Crect width='96' height='96' fill='url(%23s)'/%3E%3Ccircle cx='68' cy='28' r='10' fill='%23fde68a'/%3E\
%3Cpath d='M0 72 30 40l22 22 14-12 30 26v20H0z' fill='%2365a30d'/%3E\
%3Cpath d='M0 84 24 64l20 14 18-10 34 18v10H0z' fill='%23365314'/%3E%3C/svg%3E";

fn message() -> View {
    let demo = column(24.0)
        .child(
            ui::message()
                .end()
                .child(ui::message_avatar().child(avatar("ME")))
                .child(
                    ui::message_content()
                        .child(ui::bubble().child(ui::bubble_content("Deploying to prod real quick."))),
                ),
        )
        .child(
            ui::message()
                .child(ui::message_avatar().child(avatar("R")))
                .child(
                    ui::message_content()
                        .child(ui::bubble().muted().child(ui::bubble_content("It's 4:55 PM. On a Friday."))),
                ),
        )
        .child(
            ui::message()
                .end()
                .child(ui::message_avatar().child(avatar("ME")))
                .child(
                    ui::message_content()
                        .child(ui::bubble().child(ui::bubble_content("It's a one-line change.")))
                        .child(ui::message_footer().text(Some("Delivered".into()))),
                ),
        )
        .child(
            ui::message()
                .child(ui::message_avatar().child(avatar("R")))
                .child(
                    ui::message_content().child(
                        ui::bubble_group()
                            .child(
                                ui::bubble()
                                    .muted()
                                    .child(ui::bubble_content("It's always a one-line change 😭.")),
                            )
                            .child(
                                ui::bubble()
                                    .muted()
                                    .child(ui::bubble_content("Alright, let me take a look."))
                                    .child(
                                        ui::bubble_reactions()
                                            .accessibility_label(Some("Reactions: thumbs up".into()))
                                            .child(text("👍")),
                                    ),
                            ),
                    ),
                ),
        )
        .child(
            ui::marker().child(
                ui::marker_content("").child(
                    text("")
                        .child(text("Oliver").font_weight(FontWeight::MEDIUM))
                        .child(text(" is typing...")),
                ),
            ),
        );
    let with_attachment = column(32.0)
        .child(
            ui::message().end().child(
                ui::message_content()
                    .child(
                        ui::attachment().vertical().child(
                            ui::attachment_media()
                                .variant(ui::AttachmentMediaVariant::Image)
                                .src(Some(PHOTO.into()))
                                .alt(Some("Workspace".into())),
                        ),
                    )
                    .child(ui::bubble().child(ui::bubble_content(
                        "Here's the image. Can you add it to the PDF? Use it for the cover page.",
                    ))),
            ),
        )
        .child(
            ui::message().child(
                ui::message_content()
                    .child(ui::bubble().muted().child(ui::bubble_content(
                        "Done. Here's the PDF with the image added as the cover page.",
                    )))
                    .child(
                        ui::attachment()
                            .child(ui::attachment_media().icon(Some(IconName::FileText)))
                            .child(
                                ui::attachment_content()
                                    .child(ui::attachment_title("sales-dashboard.pdf"))
                                    .child(ui::attachment_description("PDF · 2.4 MB")),
                            )
                            .child(
                                ui::attachment_actions().child(
                                    ui::attachment_action(IconName::Download, "Download")
                                        .size(ui::ButtonSize::IconSm)
                                        .variant(ui::ButtonVariant::Secondary),
                                ),
                            ),
                    ),
            ),
        )
        .child(
            ui::message()
                .end()
                .child(ui::message_content().child(ui::bubble().child(ui::bubble_content("Thanks. Looks good.")))),
        );
    columns(demo, with_attachment)
}

#[derive(Clone, PartialEq)]
struct Line {
    id: SharedString,
    user: bool,
    text: Signal<String>,
}

const SCRIPT: [(bool, &str); 8] = [
    (
        true,
        "I'm building a chat for our app and the scroll behavior is driving me nuts. Every time the AI streams a reply, the whole thread jumps around.",
    ),
    (
        false,
        "That's the classic streaming scroll problem. Wrap your message list in MessageScroller and turn on autoScroll: the viewport pins to the bottom as tokens arrive, so users always see the latest text land in place.",
    ),
    (
        true,
        "Okay, but when someone sends a new message the view still feels jarring, like the whole conversation reloads from the top.",
    ),
    (
        false,
        "MessageScrollerItem fixes that with turn anchoring. Set scrollAnchor on the turn that should settle near the top instead of blindly snapping to the document bottom.",
    ),
    (
        true,
        "And if they've scrolled up to re-read an older answer? I don't want to yank them back down.",
    ),
    (
        false,
        "You won't. Auto-scroll only runs when the viewport is already pinned to the bottom, so scrolling up is a deliberate opt-out. When there is content they haven't seen yet, MessageScrollerButton appears at the bottom of the viewport.",
    ),
    (true, "Last one: does this work with assistive tech?"),
    (
        false,
        "MessageScrollerContent is a live region, so screen readers announce new messages as they stream in. The scroll button is a real button, disabled while you are already at the end, so it is no stop for the keyboard focus then. And with autoScroll on, a reply longer than the viewport is followed as it streams in: once it fills the space reserved under the question, the viewport sticks to its last line until you scroll away from it.",
    ),
];

fn transcript_row(line: Line) -> impl IntoElement {
    let bubble = if line.user { ui::bubble().muted() } else { ui::bubble().ghost() };
    let text = line.text;
    ui::message_scroller_item().child(
        ui::message()
            .align(if line.user { ui::MessageAlign::End } else { ui::MessageAlign::Start })
            .child(
                ui::message_content()
                    .child(bubble.child(ui::bubble_content("").text(move || Some(text.get().into())))),
            ),
    )
}

fn message_scroller() -> View {
    let lines = signal(
        SCRIPT[..4]
            .iter()
            .enumerate()
            .map(|(i, &(user, text))| Line { id: format!("m{i}").into(), user, text: signal(text.to_owned()) })
            .collect::<Vec<_>>(),
    );
    let next = move || lines.with(|l| SCRIPT.get(l.len()).copied());
    let send = move || {
        let Some((user, full)) = next() else { return };
        let id = lines.with(|l| format!("m{}", l.len())).into();
        let text = signal(if user { full.to_owned() } else { String::new() });
        lines.update(|l| l.push(Line { id, user, text }));
        if !user {
            spawn(async move {
                let words: Vec<&str> = full.split(' ').collect();
                for n in 1..=words.len() {
                    timer(std::time::Duration::from_millis(25)).await;
                    text.set(words[..n].join(" "));
                }
            });
        }
    };
    let rows = list(move || lines.with(Vec::len), move |at| {
        dynamic(move || {
            lines
                .with(|l| l.get(at.index()).cloned())
                .map(|line| transcript_row(line).into_element())
        })
    })
    .keys(move || lines.with(|l| l.iter().map(|l| l.id.clone()).collect::<Vec<_>>()));
    let card = view()
        .app_class(Some(SharedString::from(
            "flex h-[496px] w-full max-w-sm flex-col gap-0 overflow-hidden rounded-xl border border-border bg-card text-card-foreground shadow-sm",
        )))
        .child(
            view()
                .app_class(Some(SharedString::from("flex flex-row items-start gap-4 border-b border-border px-6 py-4")))
                .child(
                    view()
                        .flex_1()
                        .gap_1()
                        .child(text("New Chat").app_class(Some(SharedString::from("text-base leading-none font-semibold"))))
                        .child(
                            text("How can I help you today?")
                                .app_class(Some(SharedString::from("text-sm text-muted-foreground"))),
                        ),
                )
                .child(
                    ui::icon_button(IconName::RefreshCw, "Reset conversation")
                        .outline()
                        .on_press(move || lines.update(|l| l.truncate(4))),
                ),
        )
        .child(
            view().flex_1().min_h_0().child(
                ui::message_scroller_provider().auto_scroll(true).child(
                    ui::message_scroller()
                        .child(
                            ui::message_scroller_viewport().child(
                                ui::message_scroller_content(rows)
                                    .padding(24.0)
                                    .message_ids(move || {
                                        lines.with(|l| l.iter().map(|l| l.id.clone()).collect::<Vec<_>>())
                                    })
                                    .scroll_anchors(move || {
                                        lines.with(|l| {
                                            l.iter().filter(|l| l.user).map(|l| l.id.clone()).collect::<Vec<_>>()
                                        })
                                    }),
                            ),
                        )
                        .child(ui::message_scroller_button()),
                ),
            ),
        )
        .child(
            view()
                .app_class(Some(SharedString::from(
                    "flex flex-row items-end gap-2 border-t border-border px-6 py-4",
                )))
                .child(
                    text(move || next().map_or("No messages queued. Reset the conversation.", |(_, t)| t))
                        .number_of_lines(2)
                        .app_class(Some(SharedString::from("flex-1 text-sm text-muted-foreground"))),
                )
                .child(
                    ui::icon_button(IconName::ArrowUp, "Send")
                        .size(ui::ButtonSize::IconSm)
                        .disabled(move || next().is_none())
                        .on_press(send),
                ),
        );
    view().flex_row().gap_12().child(card).child(
        column(12.0)
            .child(note(
                "Opens at its end. Send appends the script's next message: a question anchors near the top, the reply fills the space below it.",
            ))
            .child(note("Scroll up and the button brings you back to the end. Replies stream in, and auto-scroll follows one that outgrows the view.")),
    )
}

fn bubble() -> View {
    let demo = column(32.0)
        .child(ui::bubble().end().child(ui::bubble_content("Hey there! what's up?")))
        .child(
            ui::bubble_group()
                .child(ui::bubble().muted().child(ui::bubble_content("Hey! Want to see chat bubbles?")))
                .child(
                    ui::bubble()
                        .muted()
                        .child(ui::bubble_content(
                            "I can group messages, switch sides, and keep the whole thread easy to scan.",
                        ))
                        .child(
                            ui::bubble_reactions()
                                .accessibility_label(Some("Reaction: thumbs up".into()))
                                .child(text("👍")),
                        ),
                ),
        )
        .child(ui::bubble().end().child(ui::bubble_content("Sure. Hit me with your best demo.")))
        .child(
            ui::bubble()
                .muted()
                .child(ui::bubble_content(
                    "Yes. You are reading a demo that is demoing itself. Very meta. Very on-brand.",
                ))
                .child(
                    ui::bubble_reactions()
                        .accessibility_label(Some("Reactions: thumbs up, fire, eyes, and 2 more".into()))
                        .child(text("👍"))
                        .child(text("🔥"))
                        .child(text("👀"))
                        .child(text("+2")),
                ),
        );
    let presses = signal(0_u32);
    let variants = column(20.0)
        .child(ui::bubble().child(ui::bubble_content("This is the default primary bubble.")))
        .child(ui::bubble().secondary().end().child(ui::bubble_content("This is the secondary variant.")))
        .child(ui::bubble().muted().child(ui::bubble_content("This one is muted.")))
        .child(
            ui::bubble()
                .tinted()
                .end()
                .child(ui::bubble_content("This one is tinted, from the primary color.")),
        )
        .child(ui::bubble().outline().child(ui::bubble_content("We can also use an outlined variant.")))
        .child(
            ui::bubble()
                .destructive()
                .end()
                .child(ui::bubble_content("Or a destructive variant with a reaction."))
                .child(
                    ui::bubble_reactions()
                        .accessibility_label(Some("Reaction: fire".into()))
                        .child(text("🔥")),
                ),
        )
        .child(ui::bubble().ghost().child(ui::bubble_content(
            "Ghost bubbles work for assistant text that should not be framed, and take the full width.",
        )))
        .child(
            ui::bubble().tinted().end().child(
                ui::bubble_content("I forgot my password")
                    .pressable(true)
                    .on_press(move || presses.update(|n| *n += 1)),
            ),
        )
        .child(note("").child(text(move || format!("Quick replies: {}", presses.get()))));
    columns(demo, variants)
}

fn attachment() -> View {
    let state = |state: ui::AttachmentState, icon: IconName, title: &'static str, description: &'static str| {
        ui::attachment()
            .state(state)
            .app_class(Some(SharedString::from("w-full")))
            .child(ui::attachment_media().icon(Some(icon)))
            .child(
                ui::attachment_content()
                    .child(ui::attachment_title(title))
                    .child(ui::attachment_description(description)),
            )
    };
    let remove = |name: &'static str| ui::attachment_action(IconName::X, format!("Remove {name}"));
    let states = column(8.0)
        .child(
            state(ui::AttachmentState::Idle, IconName::Clock, "selected-file.pdf", "Ready to upload")
                .child(ui::attachment_actions().child(remove("selected-file.pdf"))),
        )
        .child(
            state(ui::AttachmentState::Uploading, IconName::LoaderCircle, "design-system.zip", "Uploading · 64%")
                .child(ui::attachment_actions().child(ui::attachment_action(IconName::X, "Cancel upload"))),
        )
        .child(
            state(ui::AttachmentState::Processing, IconName::FileText, "market-research.pdf", "Processing document")
                .child(ui::attachment_actions().child(remove("market-research.pdf"))),
        )
        .child(
            state(ui::AttachmentState::Error, IconName::FileWarning, "financial-model.xlsx", "Upload failed. Try again.")
                .child(
                    ui::attachment_actions()
                        .child(ui::attachment_action(IconName::RefreshCw, "Retry upload"))
                        .child(remove("financial-model.xlsx")),
                ),
        )
        .child(
            state(ui::AttachmentState::Done, IconName::Check, "uploaded-report.pdf", "Uploaded · 1.8 MB")
                .child(ui::attachment_actions().child(remove("uploaded-report.pdf"))),
        );
    let tile = |name: &'static str, meta: &'static str| {
        ui::attachment()
            .vertical()
            .child(
                ui::attachment_media()
                    .variant(ui::AttachmentMediaVariant::Image)
                    .src(Some(PHOTO.into()))
                    .alt(Some(name.into())),
            )
            .child(
                ui::attachment_content()
                    .child(ui::attachment_title(name))
                    .child(ui::attachment_description(meta)),
            )
    };
    let demo = column(12.0)
        .child(
            ui::attachment_group()
                .child(tile("workspace.png", "PNG · 820 KB"))
                .child(tile("desk-reference.jpg", "JPG · 1.1 MB"))
                .child(tile("office-reference.jpg", "JPG · 940 KB")),
        )
        .child(
            ui::attachment()
                .app_class(Some(SharedString::from("w-full")))
                .child(ui::attachment_media().icon(Some(IconName::FileCode)))
                .child(
                    ui::attachment_content()
                        .child(ui::attachment_title("message-renderer.tsx"))
                        .child(ui::attachment_description("TypeScript · 12 KB")),
                )
                .child(ui::attachment_actions().child(remove("message-renderer.tsx"))),
        )
        .child(
            ui::attachment()
                .sm()
                .app_class(Some(SharedString::from("w-full")))
                .child(ui::attachment_media().icon(Some(IconName::FileText)))
                .child(
                    ui::attachment_content()
                        .child(ui::attachment_title("Small attachment"))
                        .child(ui::attachment_description("PDF · 2.4 MB")),
                ),
        )
        .child(
            ui::attachment()
                .xs()
                .app_class(Some(SharedString::from("w-full")))
                .child(ui::attachment_media().icon(Some(IconName::FileText)))
                .child(ui::attachment_content().child(ui::attachment_title("Extra small attachment"))),
        );
    columns(states, demo)
}

fn marker() -> View {
    let presses = signal(0_u32);
    let demo = column(32.0)
        .child(
            ui::marker()
                .child(ui::marker_icon(IconName::GitBranch))
                .child(ui::marker_content("Switched to a new branch")),
        )
        .child(
            ui::marker()
                .child(ui::marker_icon(IconName::LoaderCircle))
                .child(ui::marker_content("Thinking...")),
        )
        .child(ui::marker().separator().child(ui::marker_content("Conversation compacted")))
        .child(
            ui::marker()
                .child(ui::marker_icon(IconName::Search))
                .child(ui::marker_content("Explored 4 files")),
        )
        .child(ui::marker().child(ui::marker_content("A default marker for inline notes.")))
        .child(ui::marker().border().child(ui::marker_content("A border marker for row boundaries.")));
    let right = column(12.0)
        .child(
            ui::marker()
                .border()
                .child(ui::marker_icon(IconName::GitBranch))
                .child(ui::marker_content("Switched to release-candidate")),
        )
        .child(
            ui::marker()
                .border()
                .child(ui::marker_icon(IconName::Search))
                .child(ui::marker_content("Reviewed 8 related files")),
        )
        .child(
            ui::marker()
                .border()
                .child(ui::marker_icon(IconName::FileText))
                .child(ui::marker_content("Opened implementation notes")),
        )
        .child(view().h(px(20.0)))
        .child(
            ui::marker()
                .link(true)
                .on_press(move || presses.update(|n| *n += 1))
                .child(ui::marker_icon(IconName::GitBranch))
                .child(ui::marker_content("View the pull request")),
        )
        .child(view().h(px(20.0)))
        .child(
            ui::marker()
                .pressable(true)
                .app_class(Some(SharedString::from("transition-colors hover:text-foreground")))
                .on_press(move || presses.update(|n| *n += 1))
                .child(ui::marker_icon(IconName::RotateCcw))
                .child(ui::marker_content("Revert this change")),
        )
        .child(view().h(px(20.0)))
        .child(ui::marker().separator().child(ui::marker_content("Today")))
        .child(view().h(px(20.0)))
        .child(note("").child(text(move || format!("Pressed: {}", presses.get()))));
    columns(demo, right)
}

fn exchange(user: &'static str, reply: &'static str, marker: &'static str) -> View {
    column(24.0)
        .child(
            ui::message()
                .end()
                .child(ui::message_avatar().child(avatar("ME")))
                .child(ui::message_content().child(ui::bubble().child(ui::bubble_content(user)))),
        )
        .child(
            ui::message()
                .child(ui::message_avatar().child(avatar("AI")))
                .child(
                    ui::message_content()
                        .child(ui::bubble().muted().child(ui::bubble_content(reply)))
                        .child(ui::message_footer().text(Some("12:04".into()))),
                ),
        )
        .child(
            ui::marker()
                .child(ui::marker_icon(IconName::GitBranch))
                .child(ui::marker_content(marker)),
        )
}

fn direction() -> View {
    columns(
        view().child(ui::direction_provider(ui::Direction::Ltr).child(exchange(
            "Can you summarize the release notes?",
            "Sure. Three fixes and one new feature.",
            "Switched to a new branch",
        ))),
        view().child(ui::direction_provider(ui::Direction::Rtl).child(exchange(
            "هل يمكنك تلخيص ملاحظات الإصدار؟",
            "بالتأكيد. ثلاثة إصلاحات وميزة جديدة.",
            "تم التبديل إلى فرع جديد",
        ))),
    )
}

const LOCKFILE_ERROR: &str = "ERR_PNPM_OUTDATED_LOCKFILE  Cannot install with \"frozen-lockfile\" because \
pnpm-lock.yaml is not up to date with package.json";

const REASONING: &str = "CI installs with a frozen lockfile, so the install stops when package.json and \
pnpm-lock.yaml disagree.";

fn step(icon: IconName, title: &'static str) -> ui::TraceLineElement {
    ui::trace_line().child(ui::trace_icon(icon)).child(ui::trace_title(title))
}

fn trace() -> View {
    let presses = signal(0_u32);
    let press = move || presses.update(|n| *n += 1);
    let run = column(0.0).child(
        ui::trace()
            .child(
                ui::trace_collapsible()
                    .default_open(true)
                    .child(
                        ui::trace_collapsible_trigger().child(step(IconName::CircleCheck, "Thought for 5s")),
                    )
                    .child(ui::trace_collapsible_content().text(Some(REASONING.into()))),
            )
            .child(
                ui::trace_collapsible()
                    .child(
                        ui::trace_collapsible_trigger()
                            .child(step(IconName::CircleCheck, "Ran pnpm --version")),
                    )
                    .child(
                        ui::trace_collapsible_content()
                            .child(ui::code_block().sm().child(ui::code_block_content("10.18.0").wrap(true))),
                    ),
            )
            .child(
                ui::trace_collapsible()
                    .default_open(true)
                    .child(ui::trace_collapsible_trigger().child(
                        step(IconName::CircleAlert, "Failed to run pnpm install --frozen-lockfile").error(),
                    ))
                    .child(ui::trace_collapsible_content().child(
                        ui::code_block().sm().destructive().child(
                            ui::code_block_content(LOCKFILE_ERROR)
                                .wrap(true)
                                .app_class(Some(SharedString::from("max-h-64"))),
                        ),
                    )),
            )
            .child(
                ui::trace_collapsible()
                    .default_open(true)
                    .child(ui::trace_collapsible_trigger().child(step(IconName::Globe, "Used 2 sources")))
                    .child(
                        ui::trace_collapsible_content().child(
                            ui::trace()
                                .child(
                                    step(IconName::Globe, "pnpm install | pnpm.io")
                                        .link(true)
                                        .on_press(press)
                                        .child(ui::trace_icon(IconName::ArrowUpRight).trailing(true)),
                                )
                                .child(
                                    step(IconName::Globe, "Continuous Integration | pnpm.io")
                                        .link(true)
                                        .on_press(press)
                                        .child(ui::trace_icon(IconName::ArrowUpRight).trailing(true)),
                                ),
                        ),
                    ),
            ),
    );
    let statuses = column(32.0)
        .child(
            ui::trace()
                .child(step(IconName::CircleCheck, "Ran pnpm install"))
                .child(step(IconName::CircleAlert, "Failed to run pnpm lint").error())
                .child(step(IconName::LoaderCircle, "Running pnpm build").running())
                .child(step(IconName::Circle, "Run pnpm test").pending()),
        )
        .child(
            ui::trace()
                .child(step(IconName::Search, "Searched the docs").child(ui::trace_description("4 results")))
                .child(step(IconName::Terminal, "Ran node --version").child(ui::trace_description("0.2s")))
                .child(step(
                    IconName::FileText,
                    "Read a file whose very long name does not fit on the line it is on.md",
                )),
        )
        .child(
            ui::trace().child(
                step(IconName::FolderCode, "Edited 3 files")
                    .pressable(true)
                    .on_press(press)
                    .child(ui::trace_icon(IconName::ChevronRight).trailing(true)),
            ),
        )
        .child(note("").child(text(move || format!("Pressed: {}", presses.get()))));
    columns(run, statuses)
}

const ROUTE: &str = r#"import { streamText } from "ai"

export async function POST(request: Request) {
  const { messages } = await request.json()

  const result = streamText({
    model: "anthropic/claude-sonnet-4.5",
    messages,
  })

  return result.toUIMessageStreamResponse()
}"#;

const PATCH: &str = r#" export function Greeting({ name }: Props) {
-  return <p>Hello, {name}</p>
+  return <p className="text-sm">
+    Hello, {name}!
+  </p>
 }"#;

const TERMINAL: &str = "$ pnpm add ai @ai-sdk/react zod
Progress: resolved 412, reused 398, downloaded 14, added 14, done
Done in 2.8s using pnpm v10.18.0";

const TYPE_ERROR: &str = "TypeError: Cannot read properties of undefined (reading 'map')
    at MessageList (components/message-list.tsx:18:22)";

const SERVERS: &str = "pnpm dev";

fn code_block() -> View {
    let wrap = signal(false);
    let route = ui::code_block()
        .child(
            ui::code_block_header()
                .child(ui::code_block_title("app/api/chat/route.ts").icon(Some(IconName::FileCode)))
                .child(
                    ui::code_block_actions()
                        .child(
                            ui::icon_button(IconName::WrapText, "Wrap lines")
                                .ghost()
                                .size(ui::ButtonSize::IconXs)
                                .on_press(move || wrap.update(|on| *on = !*on)),
                        )
                        .child(ui::code_block_copy_button(ROUTE)),
                ),
        )
        .child(
            ui::code_block_lines()
                .line_numbers(true)
                .wrap(move || wrap.get())
                .children(ROUTE.lines().enumerate().map(|(at, line)| {
                    let line = ui::code_block_line(line);
                    if (5..=8).contains(&at) { line.highlighted() } else { line }
                })),
        );
    let diff = ui::code_block()
        .child(
            ui::code_block_header()
                .child(ui::code_block_title("components/greeting.tsx"))
                .child(ui::code_block_actions().child(ui::code_block_copy_button(PATCH))),
        )
        .child(ui::code_block_lines().children(PATCH.lines().map(|line| {
            let text = ui::code_block_line(&line[1..]);
            match line.as_bytes()[0] {
                b'+' => text.added(),
                b'-' => text.removed(),
                _ => text,
            }
        })));
    let terminal = ui::code_block()
        .sm()
        .child(
            ui::code_block_header()
                .child(ui::code_block_title("Terminal").icon(Some(IconName::Terminal)))
                .child(ui::code_block_actions().child(ui::code_block_copy_button(TERMINAL))),
        )
        .child(ui::code_block_content(TERMINAL).wrap(true));
    let error = ui::code_block()
        .destructive()
        .child(
            ui::code_block_header()
                .child(ui::code_block_title("Error"))
                .child(ui::code_block_actions().child(ui::code_block_copy_button(TYPE_ERROR))),
        )
        .child(ui::code_block_content(TYPE_ERROR).wrap(true));
    let bare = ui::code_block()
        .child(ui::code_block_actions().child(
            ui::code_block_copy_button(SERVERS).accessibility_label("Copy the command"),
        ))
        .child(ui::code_block_content(SERVERS));
    columns(column(16.0).child(route).child(bare), column(16.0).child(diff).child(terminal).child(error))
}

const ANSWER: &str = r#"## Why the install stops

CI installs with a **frozen lockfile**, so `pnpm install` stops when `package.json` and the lockfile disagree. See [the pnpm docs](https://pnpm.io/cli/install).

1. Install locally
2. Commit `pnpm-lock.yaml`

```sh
pnpm install && git add pnpm-lock.yaml
```

> The lockfile is part of the change.
"#;

const REPORT: &str = r#"### Checks

| Step | Time |
| :-- | --: |
| Install | 12s |
| Lint | 4s |
| Build | 31s |

- [x] Lockfile committed
- [ ] Cache the store

---

Next: *cache* the store, ~~not the modules~~.
"#;

fn stream(reply: Signal<SharedString>, streaming: Signal<bool>, shown: usize) {
    const STEP: usize = 6;
    let end = REPORT.char_indices().map(|(at, _)| at).nth(shown).unwrap_or(REPORT.len());
    reply.set(REPORT[..end].into());
    streaming.set(end < REPORT.len());
    if end < REPORT.len() {
        set_timeout(std::time::Duration::from_millis(20), move || stream(reply, streaming, shown + STEP));
    }
}

fn markdown() -> View {
    let reply = signal(SharedString::from(REPORT));
    let streaming = signal(false);
    let pressed = signal(SharedString::from("No link pressed"));
    columns(
        column(16.0)
            .child(
                ui::markdown(ANSWER)
                    .size(ui::MarkdownSize::Sm)
                    .on_link_press(move |url: &SharedString| pressed.set(url.clone())),
            )
            .child(text(move || pressed.get()).text_sm().text_color(move || nsh_base::theme().muted_foreground)),
        column(16.0)
            .child(ui::markdown(move || reply.get()).size(ui::MarkdownSize::Sm).streaming(streaming))
            .child(
                view().flex_row().child(
                    ui::button("Stream again")
                        .outline()
                        .sm()
                        .disabled(streaming)
                        .on_press(move || stream(reply, streaming, 0)),
                ),
            ),
    )
}

fn plan_questions(saved: Signal<SharedString>) -> impl IntoElement {
    let feature = |value: &'static str, label: &'static str, description: &'static str| {
        ui::questionnaire_choice(value, label).description(Some(description.into()))
    };
    let direction = ui::questionnaire_item("direction")
        .required(true)
        .child(ui::questionnaire_title("What should the agent build next?"))
        .child(ui::questionnaire_description("Choose a direction or describe another task."))
        .child(
            ui::questionnaire_choices()
                .child(feature("tool-calls", "Tool call timeline", "Show what the agent ran and what came back."))
                .child(feature("approvals", "Approval checkpoints", "Ask before sensitive or destructive actions."))
                .child(feature("handoffs", "Sub-agent handoffs", "Make delegated work and results easier to follow."))
                .child(
                    ui::questionnaire_input("Another agent feature")
                        .placeholder(Some("Describe another feature…".into())),
                ),
        )
        .child(ui::questionnaire_error());
    let signals = ui::questionnaire_item("signals")
        .multiple(true)
        .child(ui::questionnaire_title("What should every progress update include?"))
        .child(ui::questionnaire_description("Select all that apply, or skip this question."))
        .child(
            ui::questionnaire_choices()
                .child(ui::questionnaire_choice("progress", "Progress"))
                .child(ui::questionnaire_choice("decisions", "Decisions"))
                .child(ui::questionnaire_choice("risks", "Risks"))
                .child(ui::questionnaire_choice("next-step", "Next step")),
        )
        .child(ui::questionnaire_error());
    let timing = ui::questionnaire_item("timing")
        .required(true)
        .child(ui::questionnaire_title("When should work begin?"))
        .child(
            ui::questionnaire_choices()
                .child(ui::questionnaire_choice("now", "Start now"))
                .child(ui::questionnaire_choice("next-cycle", "Next development cycle"))
                .child(ui::questionnaire_choice("backlog", "Add it to the backlog")),
        )
        .child(ui::questionnaire_error());
    ui::questionnaire()
        .shortcuts(ui::QuestionnaireShortcuts::Letters)
        .on_submit(move |answers: &Vec<ui::QuestionnaireAnswer>| {
            let line = |answer: &ui::QuestionnaireAnswer| {
                let values = answer.values.join("+");
                format!("{}: {}", answer.name, if values.is_empty() { "skipped" } else { &values })
            };
            saved.set(answers.iter().map(line).collect::<Vec<_>>().join(", ").into());
        })
        .child(ui::questionnaire_progress())
        .child(direction)
        .child(signals)
        .child(timing)
        .child(
            ui::questionnaire_actions()
                .child(ui::questionnaire_previous())
                .child(ui::questionnaire_skip())
                .child(ui::questionnaire_next())
                .child(ui::questionnaire_submit().label(Some("Save plan".into()))),
        )
}

fn context_question() -> impl IntoElement {
    ui::questionnaire()
        .shortcuts(ui::QuestionnaireShortcuts::Numbers)
        .child(
            ui::questionnaire_item("context")
                .multiple(true)
                .required(true)
                .child(ui::questionnaire_title("What context should the agent inspect?"))
                .child(ui::questionnaire_description("Select every source that may affect the implementation."))
                .child(
                    ui::questionnaire_choices()
                        .child(ui::questionnaire_choice("source", "Relevant source files").default_checked(true))
                        .child(ui::questionnaire_choice("tests", "Existing tests").default_checked(true))
                        .child(ui::questionnaire_choice("docs", "Architecture documentation"))
                        .child(ui::questionnaire_choice("history", "Recent commit history").disabled(true)),
                )
                .child(ui::questionnaire_error()),
        )
        .child(
            ui::questionnaire_actions().child(ui::questionnaire_submit().label(Some("Share context".into()))),
        )
}

fn questionnaire() -> View {
    let saved = signal(SharedString::from("Nothing saved yet"));
    columns(
        column(0.0).child(plan_questions(saved)),
        column(24.0)
            .child(context_question())
            .child(text(move || saved.get()).text_sm().text_color(move || nsh_base::theme().muted_foreground)),
    )
}
