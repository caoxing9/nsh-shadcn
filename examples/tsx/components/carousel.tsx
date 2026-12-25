import { signal, Text } from "nsh";
import { Card, CardContent, Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious } from "nsh-shadcn";

export function CarouselExample() {
  const slide = signal(0);
  return (
    <Carousel class="w-full max-w-xs" onSelect={(e) => slide.set(e.index)}>
      <CarouselContent>
        <Each of={[1, 2, 3, 4, 5]}>
          {(n) => (
            <CarouselItem accessibilityLabel={`${n()} of 5`}>
              <Card>
                <CardContent class="aspect-square items-center justify-center p-6">
                  <Text class="text-4xl font-semibold">{`${n()}`}</Text>
                </CardContent>
              </Card>
            </CarouselItem>
          )}
        </Each>
      </CarouselContent>
      <CarouselPrevious />
      <CarouselNext />
    </Carousel>
  );
}
