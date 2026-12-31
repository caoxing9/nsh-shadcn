import { mount, signal, Text, View } from "nsh";
import { Button, setStyle } from "nsh-shadcn";
import { AccordionExample } from "./components/accordion";
import { AlertDialogExample } from "./components/alert-dialog";
import { AlertExample } from "./components/alert";
import { AspectRatioExample } from "./components/aspect-ratio";
import { AttachmentExample } from "./components/attachment";
import { AvatarExample } from "./components/avatar";
import { BadgeExample } from "./components/badge";
import { BreadcrumbExample } from "./components/breadcrumb";
import { BubbleExample } from "./components/bubble";
import { ButtonGroupExample } from "./components/button-group";
import { ButtonExample } from "./components/button";
import { CalendarExample } from "./components/calendar";
import { CardExample } from "./components/card";
import { CarouselExample } from "./components/carousel";
import { ChartExample } from "./components/chart";
import { CheckboxExample } from "./components/checkbox";
import { CodeBlockExample } from "./components/code-block";
import { CollapsibleExample } from "./components/collapsible";
import { ComboboxExample } from "./components/combobox";
import { CommandExample } from "./components/command";
import { ContextMenuExample } from "./components/context-menu";
import { DataTableExample } from "./components/data-table";
import { DatePickerExample } from "./components/date-picker";
import { DialogExample } from "./components/dialog";
import { DirectionExample } from "./components/direction";
import { DrawerExample } from "./components/drawer";
import { DropdownMenuExample } from "./components/dropdown-menu";
import { EmptyExample } from "./components/empty";
import { FieldExample } from "./components/field";
import { GlassExample } from "./components/glass";
import { HoverCardExample } from "./components/hover-card";
import { InputGroupExample } from "./components/input-group";
import { InputOtpExample } from "./components/input-otp";
import { InputExample } from "./components/input";
import { ItemExample } from "./components/item";
import { KbdExample } from "./components/kbd";
import { LabelExample } from "./components/label";
import { MarkdownExample } from "./components/markdown";
import { MarkerExample } from "./components/marker";
import { MenubarExample } from "./components/menubar";
import { MessageScrollerExample } from "./components/message-scroller";
import { MessageExample } from "./components/message";
import { NativeSelectExample } from "./components/native-select";
import { NavigationMenuExample } from "./components/navigation-menu";
import { PaginationExample } from "./components/pagination";
import { PopoverExample } from "./components/popover";
import { ProgressExample } from "./components/progress";
import { QuestionnaireExample } from "./components/questionnaire";
import { RadioGroupExample } from "./components/radio-group";
import { ResizableExample } from "./components/resizable";
import { ScrollAreaExample } from "./components/scroll-area";
import { SelectExample } from "./components/select";
import { SeparatorExample } from "./components/separator";
import { SheetExample } from "./components/sheet";
import { SidebarExample } from "./components/sidebar";
import { SkeletonExample } from "./components/skeleton";
import { SliderExample } from "./components/slider";
import { SonnerExample } from "./components/sonner";
import { SpinnerExample } from "./components/spinner";
import { SwitchExample } from "./components/switch";
import { TableExample } from "./components/table";
import { TabsExample } from "./components/tabs";
import { TextareaExample } from "./components/textarea";
import { ToggleGroupExample } from "./components/toggle-group";
import { ToggleExample } from "./components/toggle";
import { TooltipExample } from "./components/tooltip";
import { TraceExample } from "./components/trace";
import { TypographyExample } from "./components/typography";

const examples = [
  { id: "accordion", Example: AccordionExample },
  { id: "alert-dialog", Example: AlertDialogExample },
  { id: "alert", Example: AlertExample },
  { id: "aspect-ratio", Example: AspectRatioExample },
  { id: "attachment", Example: AttachmentExample },
  { id: "avatar", Example: AvatarExample },
  { id: "badge", Example: BadgeExample },
  { id: "breadcrumb", Example: BreadcrumbExample },
  { id: "bubble", Example: BubbleExample },
  { id: "button-group", Example: ButtonGroupExample },
  { id: "button", Example: ButtonExample },
  { id: "calendar", Example: CalendarExample },
  { id: "card", Example: CardExample },
  { id: "carousel", Example: CarouselExample },
  { id: "chart", Example: ChartExample },
  { id: "checkbox", Example: CheckboxExample },
  { id: "code-block", Example: CodeBlockExample },
  { id: "collapsible", Example: CollapsibleExample },
  { id: "combobox", Example: ComboboxExample },
  { id: "command", Example: CommandExample },
  { id: "context-menu", Example: ContextMenuExample },
  { id: "data-table", Example: DataTableExample },
  { id: "date-picker", Example: DatePickerExample },
  { id: "dialog", Example: DialogExample },
  { id: "direction", Example: DirectionExample },
  { id: "drawer", Example: DrawerExample },
  { id: "dropdown-menu", Example: DropdownMenuExample },
  { id: "empty", Example: EmptyExample },
  { id: "field", Example: FieldExample },
  { id: "glass", Example: GlassExample },
  { id: "hover-card", Example: HoverCardExample },
  { id: "input-group", Example: InputGroupExample },
  { id: "input-otp", Example: InputOtpExample },
  { id: "input", Example: InputExample },
  { id: "item", Example: ItemExample },
  { id: "kbd", Example: KbdExample },
  { id: "label", Example: LabelExample },
  { id: "markdown", Example: MarkdownExample },
  { id: "marker", Example: MarkerExample },
  { id: "menubar", Example: MenubarExample },
  { id: "message-scroller", Example: MessageScrollerExample },
  { id: "message", Example: MessageExample },
  { id: "native-select", Example: NativeSelectExample },
  { id: "navigation-menu", Example: NavigationMenuExample },
  { id: "pagination", Example: PaginationExample },
  { id: "popover", Example: PopoverExample },
  { id: "progress", Example: ProgressExample },
  { id: "questionnaire", Example: QuestionnaireExample },
  { id: "radio-group", Example: RadioGroupExample },
  { id: "resizable", Example: ResizableExample },
  { id: "scroll-area", Example: ScrollAreaExample },
  { id: "select", Example: SelectExample },
  { id: "separator", Example: SeparatorExample },
  { id: "sheet", Example: SheetExample },
  { id: "sidebar", Example: SidebarExample },
  { id: "skeleton", Example: SkeletonExample },
  { id: "slider", Example: SliderExample },
  { id: "sonner", Example: SonnerExample },
  { id: "spinner", Example: SpinnerExample },
  { id: "switch", Example: SwitchExample },
  { id: "table", Example: TableExample },
  { id: "tabs", Example: TabsExample },
  { id: "textarea", Example: TextareaExample },
  { id: "toggle-group", Example: ToggleGroupExample },
  { id: "toggle", Example: ToggleExample },
  { id: "tooltip", Example: TooltipExample },
  { id: "trace", Example: TraceExample },
  { id: "typography", Example: TypographyExample },
];

function App() {
  const at = signal(0);
  const move = (by: number) => at.update((i) => (i + by + examples.length) % examples.length);
  return (
    <View class="flex-1 bg-background text-foreground">
      <View class="flex-row items-center gap-2 border-b border-border p-2">
        <Button label="Previous" size="sm" variant="outline" onPress={() => move(-1)} />
        <Button label="Next" size="sm" variant="outline" onPress={() => move(1)} />
        <Button label="Nova" size="sm" variant="outline" onPress={() => setStyle("nova")} />
        <Button label="New York" size="sm" variant="outline" onPress={() => setStyle("new-york")} />
        <Text class="font-mono text-sm">{`Example: ${examples[at()].id}`}</Text>
      </View>
      <View class="flex-1 items-stretch p-6">
        <Each of={[examples[at()]]} key={(example) => example.id}>
          {(example) => {
            const { Example } = example();
            return <Example />;
          }}
        </Each>
      </View>
    </View>
  );
}

mount(App);
