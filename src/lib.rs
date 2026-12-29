//! [shadcn/ui](https://ui.shadcn.com) for native Rust apps, on desktop and
//! mobile: the same components, with the same variants, sizes and look,
//! drawn with native views by [NSH](https://nsh.dev) (Native Shell), on
//! `nsh-base`'s behavior. Rust apps call them; TSX apps install the crate
//! with `nsh add nsh-shadcn` and import the same components.
//!
//! ```ignore
//! use nsh_shadcn as ui;
//!
//! #[component]
//! fn App() -> impl IntoElement {
//!     view()
//!         .child(ui::button("Save").on_press(|| save()))
//!         .child(ui::button("Delete").destructive())
//!         .child(ui::button("Cancel").outline().sm())
//! }
//! ```
//!
//! Each component draws with shadcn's own Tailwind classes (`src/ui/*.rs`
//! keeps them next to the shadcn source they come from), on the app's
//! theme: shadcn's tokens, which NSH's theme already is. An app restyles a
//! component as it would in shadcn, with `.app_class(..)`: its classes come
//! last, so they win.

mod cn;
pub mod icon;
mod report;
pub mod style;
pub mod theme;
mod touch;
mod ui;

pub use icon::{IconName, IconSource, icon, labeled_icon};
/// The calendar's date type (`chrono`'s), so an app needs no `chrono`
/// dependency of its own: `NaiveDate::from_ymd_opt(2025, 6, 12)`.
pub use chrono::NaiveDate;
/// The value of a [`Calendar`]: one date or a range; `CalendarValue` its
/// controlled `selected`, `CalendarMonth` its `default_month`.
pub use nsh_base::{CalendarMonth, CalendarValue, Date};
pub use ui::button::{Button, ButtonElement, ButtonEvent, ButtonSize, ButtonVariant, button_variants};
#[allow(unused_imports)]
pub use ui::{basics::*, chat::*, forms::*, layout::*, menus::*, overlays::*};

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

/// A button: `button("Save").on_press(save)`, `button("Delete").destructive()`.
/// A label that changes is given to the element: `.label(move || Some(..))`.
pub fn button(label: impl Into<SharedString>) -> ButtonElement {
    ui::button::button().label(Some(label.into()))
}

/// A button showing only `icon`, 36 points square; `label` is what screen
/// readers say: `icon_button(IconName::Plus, "Add")`.
pub fn icon_button(icon: impl Into<ImageSrc>, label: impl Into<SharedString>) -> ButtonElement {
    ui::button::button()
        .icon(Some(icon))
        .size(ButtonSize::Icon)
        .accessibility_label(Some(label.into()))
}

#[native_module("nsh-shadcn")]
fn native(registry: &mut Registry) {
    registry.register::<Button>();
    registry.register::<Alert>();
    registry.register::<AlertTitle>();
    registry.register::<AlertDescription>();
    registry.register::<AspectRatio>();
    registry.register::<Avatar>();
    registry.register::<AvatarBadge>();
    registry.register::<AvatarGroup>();
    registry.register::<AvatarGroupCount>();
    registry.register::<Badge>();
    registry.register::<Breadcrumb>();
    registry.register::<BreadcrumbList>();
    registry.register::<BreadcrumbItem>();
    registry.register::<BreadcrumbLink>();
    registry.register::<BreadcrumbPage>();
    registry.register::<BreadcrumbSeparator>();
    registry.register::<BreadcrumbEllipsis>();
    registry.register::<Card>();
    registry.register::<CardHeader>();
    registry.register::<CardTitle>();
    registry.register::<CardDescription>();
    registry.register::<CardAction>();
    registry.register::<CardContent>();
    registry.register::<CardFooter>();
    registry.register::<DataTable>();
    registry.register::<Empty>();
    registry.register::<EmptyHeader>();
    registry.register::<EmptyMedia>();
    registry.register::<EmptyTitle>();
    registry.register::<EmptyDescription>();
    registry.register::<EmptyContent>();
    registry.register::<Item>();
    registry.register::<ItemGroup>();
    registry.register::<ItemSeparator>();
    registry.register::<ItemMedia>();
    registry.register::<ItemContent>();
    registry.register::<ItemTitle>();
    registry.register::<ItemDescription>();
    registry.register::<ItemActions>();
    registry.register::<ItemHeader>();
    registry.register::<ItemFooter>();
    registry.register::<Kbd>();
    registry.register::<KbdGroup>();
    registry.register::<Label>();
    registry.register::<Pagination>();
    registry.register::<PaginationContent>();
    registry.register::<PaginationItem>();
    registry.register::<PaginationLink>();
    registry.register::<PaginationPrevious>();
    registry.register::<PaginationNext>();
    registry.register::<PaginationEllipsis>();
    registry.register::<Progress>();
    registry.register::<Separator>();
    registry.register::<Skeleton>();
    registry.register::<Spinner>();
    registry.register::<Table>();
    registry.register::<TableHeader>();
    registry.register::<TableBody>();
    registry.register::<TableFooter>();
    registry.register::<TableRow>();
    registry.register::<TableHead>();
    registry.register::<TableCell>();
    registry.register::<TableCaption>();
    registry.register::<ButtonGroup>();
    registry.register::<ButtonGroupText>();
    registry.register::<ButtonGroupSeparator>();
    registry.register::<Checkbox>();
    registry.register::<InputGroup>();
    registry.register::<InputGroupAddon>();
    registry.register::<InputGroupButton>();
    registry.register::<InputGroupText>();
    registry.register::<InputGroupInput>();
    registry.register::<InputGroupTextarea>();
    registry.register::<InputOtp>();
    registry.register::<NativeSelect>();
    registry.register::<Slider>();
    registry.register::<Toggle>();
    registry.register::<ToggleGroup>();
    registry.register::<ToggleGroupItem>();
    registry.register::<FieldSet>();
    registry.register::<FieldLegend>();
    registry.register::<FieldGroup>();
    registry.register::<Field>();
    registry.register::<FieldContent>();
    registry.register::<FieldLabel>();
    registry.register::<FieldTitle>();
    registry.register::<FieldDescription>();
    registry.register::<FieldSeparator>();
    registry.register::<FieldError>();
    registry.register::<ui::forms::Input>();
    registry.register::<Textarea>();
    registry.register::<RadioGroup>();
    registry.register::<RadioGroupItem>();
    registry.register::<Switch>();
    registry.register::<ui::overlays::Dialog>();
    registry.register::<DialogContent>();
    registry.register::<DialogHeader>();
    registry.register::<DialogFooter>();
    registry.register::<DialogTitle>();
    registry.register::<DialogDescription>();
    registry.register::<DialogClose>();
    registry.register::<AlertDialog>();
    registry.register::<AlertDialogContent>();
    registry.register::<AlertDialogHeader>();
    registry.register::<AlertDialogFooter>();
    registry.register::<AlertDialogTitle>();
    registry.register::<AlertDialogDescription>();
    registry.register::<AlertDialogMedia>();
    registry.register::<AlertDialogAction>();
    registry.register::<AlertDialogCancel>();
    registry.register::<Sheet>();
    registry.register::<SheetContent>();
    registry.register::<SheetHeader>();
    registry.register::<SheetFooter>();
    registry.register::<SheetTitle>();
    registry.register::<SheetDescription>();
    registry.register::<SheetClose>();
    registry.register::<Drawer>();
    registry.register::<DrawerContent>();
    registry.register::<DrawerHeader>();
    registry.register::<DrawerFooter>();
    registry.register::<DrawerTitle>();
    registry.register::<DrawerDescription>();
    registry.register::<DrawerClose>();
    registry.register::<Popover>();
    registry.register::<PopoverContent>();
    registry.register::<PopoverHeader>();
    registry.register::<PopoverTitle>();
    registry.register::<PopoverDescription>();
    registry.register::<HoverCard>();
    registry.register::<HoverCardContent>();
    registry.register::<Tooltip>();
    registry.register::<TooltipContent>();
    registry.register::<Toaster>();
    registry.register::<DropdownMenu>();
    registry.register::<DropdownMenuTrigger>();
    registry.register::<DropdownMenuItem>();
    registry.register::<DropdownMenuCheckboxItem>();
    registry.register::<DropdownMenuRadioItem>();
    registry.register::<DropdownMenuLabel>();
    registry.register::<DropdownMenuSeparator>();
    registry.register::<DropdownMenuShortcut>();
    registry.register::<DropdownMenuSub>();
    registry.register::<ContextMenu>();
    registry.register::<ContextMenuItem>();
    registry.register::<ContextMenuCheckboxItem>();
    registry.register::<ContextMenuRadioItem>();
    registry.register::<ContextMenuLabel>();
    registry.register::<ContextMenuSeparator>();
    registry.register::<ContextMenuShortcut>();
    registry.register::<ContextMenuSub>();
    registry.register::<Menubar>();
    registry.register::<MenubarMenu>();
    registry.register::<MenubarItem>();
    registry.register::<MenubarCheckboxItem>();
    registry.register::<MenubarRadioItem>();
    registry.register::<MenubarLabel>();
    registry.register::<MenubarSeparator>();
    registry.register::<MenubarShortcut>();
    registry.register::<MenubarSub>();
    registry.register::<Select>();
    registry.register::<Combobox>();
    registry.register::<Command>();
    registry.register::<NavigationMenu>();
    registry.register::<NavigationMenuList>();
    registry.register::<NavigationMenuItem>();
    registry.register::<NavigationMenuLink>();
    registry.register::<NavigationMenuIndicator>();
    registry.register::<Tabs>();
    registry.register::<TabsList>();
    registry.register::<TabsTrigger>();
    registry.register::<TabsContent>();
    registry.register::<Accordion>();
    registry.register::<AccordionItem>();
    registry.register::<AccordionTrigger>();
    registry.register::<AccordionContent>();
    registry.register::<Collapsible>();
    registry.register::<CollapsibleTrigger>();
    registry.register::<CollapsibleContent>();
    registry.register::<ScrollArea>();
    registry.register::<ScrollBar>();
    registry.register::<ResizablePanelGroup>();
    registry.register::<ResizablePanel>();
    registry.register::<Carousel>();
    registry.register::<CarouselContent>();
    registry.register::<CarouselItem>();
    registry.register::<CarouselPrevious>();
    registry.register::<CarouselNext>();
    registry.register::<Calendar>();
    registry.register::<ChartContainer>();
    registry.register::<ChartTooltipContent>();
    registry.register::<ChartLegendContent>();
    registry.register::<SidebarProvider>();
    registry.register::<Sidebar>();
    registry.register::<SidebarHeader>();
    registry.register::<SidebarFooter>();
    registry.register::<SidebarContent>();
    registry.register::<SidebarGroup>();
    registry.register::<SidebarGroupLabel>();
    registry.register::<SidebarGroupContent>();
    registry.register::<SidebarMenu>();
    registry.register::<SidebarMenuItem>();
    registry.register::<SidebarMenuButton>();
    registry.register::<SidebarMenuAction>();
    registry.register::<SidebarMenuSub>();
    registry.register::<SidebarMenuSubItem>();
    registry.register::<SidebarMenuSubButton>();
    registry.register::<SidebarSeparator>();
    registry.register::<SidebarTrigger>();
    registry.register::<SidebarRail>();
    registry.register::<SidebarInset>();
    registry.register::<SidebarInput>();
    registry.register::<SidebarGroupAction>();
    registry.register::<SidebarMenuBadge>();
    registry.register::<SidebarMenuSkeleton>();
    registry.register::<MessageGroup>();
    registry.register::<Message>();
    registry.register::<MessageAvatar>();
    registry.register::<MessageContent>();
    registry.register::<MessageHeader>();
    registry.register::<MessageFooter>();
    registry.register::<BubbleGroup>();
    registry.register::<Bubble>();
    registry.register::<BubbleContent>();
    registry.register::<BubbleReactions>();
    registry.register::<Attachment>();
    registry.register::<AttachmentMedia>();
    registry.register::<AttachmentContent>();
    registry.register::<AttachmentTitle>();
    registry.register::<AttachmentDescription>();
    registry.register::<AttachmentActions>();
    registry.register::<AttachmentAction>();
    registry.register::<AttachmentTrigger>();
    registry.register::<AttachmentGroup>();
    registry.register::<Marker>();
    registry.register::<MarkerIcon>();
    registry.register::<MarkerContent>();
    registry.register::<MessageScrollerProvider>();
    registry.register::<MessageScroller>();
    registry.register::<MessageScrollerViewport>();
    registry.register::<MessageScrollerContent>();
    registry.register::<MessageScrollerItem>();
    registry.register::<MessageScrollerButton>();
    registry.register::<DirectionProvider>();
    registry.register::<Trace>();
    registry.register::<TraceLine>();
    registry.register::<TraceIcon>();
    registry.register::<TraceTitle>();
    registry.register::<TraceDescription>();
    registry.register::<TraceCollapsible>();
    registry.register::<TraceCollapsibleTrigger>();
    registry.register::<TraceCollapsibleContent>();
    registry.register::<Questionnaire>();
    registry.register::<QuestionnaireProgress>();
    registry.register::<QuestionnaireItem>();
    registry.register::<QuestionnaireTitle>();
    registry.register::<QuestionnaireDescription>();
    registry.register::<QuestionnaireChoices>();
    registry.register::<QuestionnaireChoice>();
    registry.register::<QuestionnaireInput>();
    registry.register::<QuestionnaireError>();
    registry.register::<QuestionnaireActions>();
    registry.register::<QuestionnairePrevious>();
    registry.register::<QuestionnaireSkip>();
    registry.register::<QuestionnaireNext>();
    registry.register::<QuestionnaireSubmit>();
    registry.register::<Markdown>();
    registry.register::<CodeBlock>();
    registry.register::<CodeBlockHeader>();
    registry.register::<CodeBlockTitle>();
    registry.register::<CodeBlockActions>();
    registry.register::<CodeBlockCopyButton>();
    registry.register::<CodeBlockContent>();
    registry.register::<CodeBlockLine>();
    registry.register::<CodeBlockFooter>();
    ui::register_modules(registry);
    style::register(registry);
}

#[cfg(test)]
mod tests;
