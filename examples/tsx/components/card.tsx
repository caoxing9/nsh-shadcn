import { Text } from "nsh";
import { Button, Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "nsh-shadcn";

export function CardExample() {
  return (
    <Card class="w-full max-w-sm">
      <CardHeader
        action={
          <CardAction>
            <Button label="Sign up" variant="link" />
          </CardAction>
        }
      >
        <CardTitle title="Login to your account" />
        <CardDescription description="Enter your email below to login to your account" />
      </CardHeader>
      <CardContent>
        <Text class="text-sm">The card's body.</Text>
      </CardContent>
      <CardFooter>
        <Button label="Login" class="w-full" />
      </CardFooter>
    </Card>
  );
}
