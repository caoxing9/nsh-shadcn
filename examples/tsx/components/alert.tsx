import { View } from "nsh";
import { Alert, AlertDescription, AlertTitle } from "nsh-shadcn";

export function AlertExample() {
  return (
    <View class="gap-4">
      <Alert icon="circle-check">
        <AlertTitle title="Success! Your changes have been saved" />
        <AlertDescription description="This is an alert with icon, title and description." />
      </Alert>
      <Alert variant="destructive" icon="circle-alert">
        <AlertTitle title="Unable to process your payment." />
        <AlertDescription description="Please verify your billing information and try again." />
      </Alert>
    </View>
  );
}
