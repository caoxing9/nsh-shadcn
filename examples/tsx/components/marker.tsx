import { View } from "nsh";
import { Marker, MarkerContent, MarkerIcon } from "nsh-shadcn";

export function MarkerExample() {
  return (
    <View class="gap-4">
      <Marker>
        <MarkerIcon icon="search" />
        <MarkerContent text="Explored 4 files" />
      </Marker>
      <Marker variant="separator">
        <MarkerContent text="Today" />
      </Marker>
    </View>
  );
}
