import { signal, Text, View } from "nsh";
import { DataTable, type DataTableColumn, type DataTableSorting, Input } from "nsh-shadcn";

const payments = [
  { id: "m5gr84i9", email: "ken99@example.com", status: "Success", amount: 316 },
  { id: "3u1reuv4", email: "abe45@example.com", status: "Success", amount: 242 },
  { id: "derv1ws0", email: "monserrat44@example.com", status: "Processing", amount: 837 },
];

type Payment = (typeof payments)[number];

const columns: DataTableColumn[] = [
  { key: "email", title: "Email", sortable: true },
  { key: "status", title: "Status", size: 130, sortable: true },
  { key: "amount", title: "Amount", size: 120, align: "end", sortable: true, pinned: "right" },
];

const compare = (a: Payment, b: Payment, key: keyof Payment) =>
  typeof a[key] === "number" ? Number(a[key]) - Number(b[key]) : String(a[key]).localeCompare(String(b[key]));

export function DataTableExample() {
  const filter = signal("");
  const sorting = signal<DataTableSorting[]>([]);
  const selected = signal<string[]>([]);
  const rows = () =>
    payments
      .filter((p) => p.email.includes(filter()))
      .sort((a, b) => {
        for (const { column, desc } of sorting()) {
          const order = compare(a, b, column as keyof Payment);
          if (order !== 0) return desc ? -order : order;
        }
        return 0;
      });
  const toggle = (id: string, on: boolean) =>
    selected.update((ids) => (on ? [...ids, id] : ids.filter((other) => other !== id)));
  return (
    <View class="gap-4">
      <Input class="max-w-sm" placeholder="Filter emails..." value={filter()} onChange={(e) => filter.set(e.value)} />
      <DataTable
        columns={columns}
        data={rows()}
        sorting={sorting()}
        onSortingChange={(e) => sorting.set(e.sorting)}
        selectable
        selectedRows={rows().flatMap((row, at) => (selected().includes(row.id) ? [at] : []))}
        onSelectRow={(e) => toggle(rows()[e.row]!.id, e.selected)}
        onSelectAll={(e) => selected.set(e.selected ? rows().map((row) => row.id) : [])}
        accessibilityLabel="Payments"
      />
      <Text class="text-sm text-muted-foreground">{`${selected().length} of ${rows().length} row(s) selected.`}</Text>
    </View>
  );
}
