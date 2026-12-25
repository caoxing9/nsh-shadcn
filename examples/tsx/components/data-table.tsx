import { signal, Text, View } from "nsh";
import { Button, Checkbox, Input, Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "nsh-shadcn";

const payments = [
  { id: "m5gr84i9", email: "ken99@example.com", amount: 316 },
  { id: "3u1reuv4", email: "abe45@example.com", amount: 242 },
  { id: "derv1ws0", email: "monserrat44@example.com", amount: 837 },
];

export function DataTableExample() {
  const filter = signal("");
  const descending = signal(false);
  const selected = signal<string[]>([]);
  const rows = () =>
    payments
      .filter((p) => p.email.includes(filter()))
      .sort((a, b) => a.email.localeCompare(b.email) * (descending() ? -1 : 1));
  const toggle = (id: string, on: boolean) =>
    selected.update((ids) => (on ? [...ids, id] : ids.filter((other) => other !== id)));
  return (
    <View class="gap-4">
      <Input class="max-w-sm" placeholder="Filter emails..." value={filter()} onChange={(e) => filter.set(e.value)} />
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead text="" class="w-10" />
            <TableHead class="flex-1">
              <Button
                label="Email"
                variant="ghost"
                icon="arrow-up-down"
                class="self-start"
                onPress={() => descending.update((on) => !on)}
              />
            </TableHead>
            <TableHead text="Amount" class="w-[120px] text-right" />
          </TableRow>
        </TableHeader>
        <TableBody>
          <Each of={rows()} key={(row) => row.id}>
            {(row) => (
              <TableRow selected={selected().includes(row().id)}>
                <TableCell class="w-10">
                  <Checkbox
                    checked={selected().includes(row().id)}
                    onCheckedChange={(e) => toggle(row().id, e.checked)}
                    accessibilityLabel={`Select ${row().email}`}
                  />
                </TableCell>
                <TableCell text={row().email} class="flex-1" />
                <TableCell text={`$${row().amount.toFixed(2)}`} class="w-[120px] text-right" />
              </TableRow>
            )}
          </Each>
        </TableBody>
      </Table>
      <Text class="text-sm text-muted-foreground">{`${selected().length} of ${rows().length} row(s) selected.`}</Text>
    </View>
  );
}
