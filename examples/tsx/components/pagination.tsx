import { signal } from "nsh";
import {
  Pagination,
  PaginationContent,
  PaginationItem,
  PaginationLink,
  PaginationNext,
  PaginationPrevious,
} from "nsh-shadcn";

export function PaginationExample() {
  const page = signal(1);
  return (
    <Pagination>
      <PaginationContent>
        <PaginationItem>
          <PaginationPrevious onPress={() => page.update((n) => Math.max(1, n - 1))} />
        </PaginationItem>
        <Each of={[1, 2, 3]}>
          {(n) => (
            <PaginationItem>
              <PaginationLink label={`${n()}`} isActive={page() === n()} onPress={() => page.set(n())} />
            </PaginationItem>
          )}
        </Each>
        <PaginationItem>
          <PaginationNext onPress={() => page.update((n) => Math.min(3, n + 1))} />
        </PaginationItem>
      </PaginationContent>
    </Pagination>
  );
}
