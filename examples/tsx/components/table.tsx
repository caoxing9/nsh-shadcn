import { Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow } from "nsh-shadcn";

const invoices = [
  { id: "INV001", status: "Paid", amount: "$250.00" },
  { id: "INV002", status: "Pending", amount: "$150.00" },
];

export function TableExample() {
  return (
    <Table>
      {/* A row is a flex row: give a column's cells the same width (or flex-1) to line them up. */}
      <TableCaption caption="A list of your recent invoices." />
      <TableHeader>
        <TableRow>
          <TableHead text="Invoice" class="w-[100px]" />
          <TableHead text="Status" class="flex-1" />
          <TableHead text="Amount" class="w-[120px] text-right" />
        </TableRow>
      </TableHeader>
      <TableBody>
        <Each of={invoices}>
          {(row) => (
            <TableRow>
              <TableCell text={row().id} class="w-[100px] font-medium" />
              <TableCell text={row().status} class="flex-1" />
              <TableCell text={row().amount} class="w-[120px] text-right" />
            </TableRow>
          )}
        </Each>
      </TableBody>
    </Table>
  );
}
