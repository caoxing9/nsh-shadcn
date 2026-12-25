import { signal } from "nsh";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
} from "nsh-shadcn";

export function AlertDialogExample() {
  const deleted = signal(false);
  return (
    <AlertDialog trigger={<Button label="Delete account" variant="outline" />}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle text="Are you absolutely sure?" />
          <AlertDialogDescription text="This action cannot be undone." />
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel label="Cancel" />
          <AlertDialogAction label="Continue" onPress={() => deleted.set(true)} />
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
