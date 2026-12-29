//! [`Alert`] and its parts, after shadcn/ui's `alert.tsx` (new-york-v4).
//!
//! The classes are shadcn's `alertVariants` and parts, word for word,
//! except:
//!
//! - `border` is `border border-border` (shadcn's global
//!   `* { @apply border-border }`).
//! - `has-[>svg]:grid-cols-[calc(var(--spacing)*4)_1fr] has-[>svg]:gap-x-3`
//!   and `[&>svg]:size-4 [&>svg]:translate-y-0.5 [&>svg]:text-current`
//!   style an icon in the alert; NSH has no `:has()` or child selectors, so
//!   the `icon` prop places the icon, which takes those classes, and the
//!   grid takes `grid-cols-[1rem_1fr] gap-x-3` (NSH has no `calc()`;
//!   `--spacing` × 4 is 1rem).
//! - The destructive variant's `*:data-[slot=alert-description]:text-destructive/90`
//!   colors the description; the alert tells its [`AlertDescription`] its
//!   variant (a context), which takes `text-destructive/90`.
//! - `AlertDescription`'s `[&_p]:leading-relaxed` styles the paragraphs
//!   in it: a paragraph the app puts in it (a child) takes
//!   `leading-relaxed` itself. Its `description` is its own text, as
//!   shadcn's text written straight in it, at its line height.

use nsh_core::prelude::*;

use super::cls;
use crate::cn::cn;
use crate::icon::{IconSource, icon};
use crate::style::{Part, Style, data};

const BASE: &str = "relative grid w-full grid-cols-[0_1fr] items-start gap-y-0.5 rounded-lg border \
    border-border px-4 py-3 text-sm";
const WITH_ICON: &str = "grid-cols-[1rem_1fr] gap-x-3";
const ICON: &str = "size-4 translate-y-0.5 text-current";
const TITLE: &str = "col-start-2 line-clamp-1 min-h-4 font-medium tracking-tight";
const DESCRIPTION: &str =
    "col-start-2 grid justify-items-start gap-1 text-sm text-muted-foreground";
#[cfg(test)]
const PARAGRAPH: &str = "leading-relaxed";
const DESTRUCTIVE_DESCRIPTION: &str = "text-destructive/90";

/// How an alert looks: shadcn's `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AlertVariant {
    /// The card's colors.
    #[default]
    Default,
    /// An error: destructive text.
    Destructive,
}

impl AlertVariant {
    fn part(self) -> &'static Part {
        match self {
            AlertVariant::Default => &data::ALERT_VARIANT_DEFAULT,
            AlertVariant::Destructive => &data::ALERT_VARIANT_DESTRUCTIVE,
        }
    }

    fn bar(self) -> &'static Part {
        match self {
            AlertVariant::Default => &data::ALERT_BAR_DEFAULT,
            AlertVariant::Destructive => &data::ALERT_BAR_DESTRUCTIVE,
        }
    }

    fn new_york(self) -> &'static str {
        match self {
            AlertVariant::Default => "bg-card text-card-foreground",
            AlertVariant::Destructive => "bg-card text-destructive",
        }
    }
}

fn alert_classes(style: Style, variant: AlertVariant, has_icon: bool) -> SharedString {
    cn([
        style.of(BASE, &data::ALERT),
        if has_icon { style.of(WITH_ICON, &data::ALERT_WITH_ICON) } else { "" },
        style.of(variant.new_york(), variant.part()),
    ])
}

fn icon_classes(style: Style) -> SharedString {
    cn([style.of(ICON, &data::ALERT_GLYPH), style.of("", &data::ALERT_GLYPH_SIZE)])
}

fn bar_classes(style: Style, variant: AlertVariant) -> Option<SharedString> {
    let bar = style.of("", &data::ALERT_BAR);
    (!bar.is_empty()).then(|| cn([bar, style.of("", variant.bar())]))
}

fn title_classes(style: Style, beside_icon: bool) -> SharedString {
    cn([
        style.of(TITLE, &data::ALERT_TITLE),
        if beside_icon { style.of("", &data::ALERT_BESIDE_ICON) } else { "" },
    ])
}

fn description_classes(style: Style, variant: AlertVariant, beside_icon: bool) -> SharedString {
    cn([
        style.of(DESCRIPTION, &data::ALERT_DESCRIPTION),
        if beside_icon { style.of("", &data::ALERT_BESIDE_ICON) } else { "" },
        match variant {
            AlertVariant::Default => "",
            AlertVariant::Destructive => {
                style.of(DESTRUCTIVE_DESCRIPTION, &data::ALERT_DESCRIPTION_DESTRUCTIVE)
            }
        },
    ])
}

#[derive(Clone, Copy)]
struct AlertContext {
    variant: Prop<AlertVariant>,
    icon: Prop<IconSource>,
}

impl AlertContext {
    fn has_icon(self) -> bool {
        self.icon.get().is_some()
    }
}

/// The props of [`Alert`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertProps {
    /// `default` or `destructive`.
    #[prop(default)]
    pub variant: Prop<AlertVariant>,
    /// An icon at the alert's start, 16 points, beside the title.
    #[prop(default)]
    pub icon: Prop<IconSource>,
    /// The title and description.
    pub children: Prop<Children>,
}

/// shadcn's Alert: a bordered callout, an icon beside its title and
/// description. Screen readers hear it as an alert.
#[component]
pub fn Alert(props: AlertProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(AlertContext { variant: props.variant, icon: props.icon });
    view()
        .role(AccessibilityRole::Alert)
        .app_class(move || {
            cls(alert_classes(
                Style::current(),
                props.variant.get(),
                props.icon.get().is_some(),
            ))
        })
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|name| icon(name).app_class(move || cls(icon_classes(Style::current()))).into_element())
        }))
        .child(props.children)
        .child(dynamic(move || {
            bar_classes(Style::current(), props.variant.get())
                .map(|bar| view().app_class(cls(bar)).into_element())
        }))
}

impl AlertElement {
    /// `.variant(AlertVariant::Destructive)`.
    pub fn destructive(self) -> Self {
        self.variant(AlertVariant::Destructive)
    }
}

/// The props of [`AlertTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertTitleProps {
    /// The title, on one line.
    pub title: Prop<Option<SharedString>>,
    /// Content after the title.
    pub children: Prop<Children>,
}

/// shadcn's AlertTitle: one line, medium weight.
#[component]
pub fn AlertTitle(props: AlertTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let alert = use_context::<AlertContext>();
    text(move || props.title.get().unwrap_or_default())
        .app_class(move || {
            cls(title_classes(Style::current(), alert.is_some_and(AlertContext::has_icon)))
        })
        .child(props.children)
}

/// The props of [`AlertDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDescriptionProps {
    /// The description's text (none when empty).
    pub description: Prop<Option<SharedString>>,
    /// Content after it: paragraphs (`leading-relaxed`), a list.
    pub children: Prop<Children>,
}

/// shadcn's AlertDescription: muted text under the title (destructive in a
/// destructive alert).
#[component]
pub fn AlertDescription(props: AlertDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let alert = use_context::<AlertContext>();
    let description = props.description;
    view()
        .app_class(move || {
            cls(description_classes(
                Style::current(),
                alert.map(|a| a.variant.get()).unwrap_or_default(),
                alert.is_some_and(AlertContext::has_icon),
            ))
        })
        .child(dynamic(move || {
            description
                .get()
                .filter(|d| !d.is_empty())
                .map(|d| text(d).into_element())
        }))
        .child(props.children)
}

pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Alert>();
    registry.register::<AlertTitle>();
    registry.register::<AlertDescription>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = Vec::new();
        let variants = [AlertVariant::Default, AlertVariant::Destructive];
        for (style, variant) in Style::ALL.iter().flat_map(|&s| variants.map(|v| (s, v))) {
            all.push(icon_classes(style));
            all.extend(bar_classes(style, variant));
            for has_icon in [false, true] {
                all.push(alert_classes(style, variant, has_icon));
                all.push(title_classes(style, has_icon));
                all.push(description_classes(style, variant, has_icon));
            }
        }
        super::super::assert_known(all.iter().map(|s| s.as_ref()).chain([PARAGRAPH]));
    }
}
