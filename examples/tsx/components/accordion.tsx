import { Text } from "nsh";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "nsh-shadcn";

export function AccordionExample() {
  return (
    <Accordion collapsible defaultValue={["shipping"]} class="w-full">
      <AccordionItem value="product">
        <AccordionTrigger label="Product Information" />
        <AccordionContent>
          <Text>Our flagship product combines technology with sleek design.</Text>
        </AccordionContent>
      </AccordionItem>
      <AccordionItem value="shipping">
        <AccordionTrigger label="Shipping Details" />
        <AccordionContent>
          <Text>Standard delivery takes 3-5 business days.</Text>
        </AccordionContent>
      </AccordionItem>
    </Accordion>
  );
}
