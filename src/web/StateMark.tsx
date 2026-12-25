import {
  Check,
  CircleAlert,
  CircleCheck,
  CircleDashed,
  TriangleAlert,
} from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";

/** `translated`: there is a text, and nothing says whether it is right. */
export type State =
  | "good"
  | "pointedOut"
  | "toCorrect"
  | "untranslated"
  | "translated";

const MARKS = {
  good: { icon: CircleCheck, box: "bg-good/15", color: "text-good" },
  pointedOut: {
    icon: TriangleAlert,
    box: "bg-pointed-out/15",
    color: "text-pointed-out",
  },
  toCorrect: {
    icon: CircleAlert,
    box: "bg-destructive/15",
    color: "text-destructive",
  },
  untranslated: {
    icon: CircleDashed,
    box: "bg-muted",
    color: "text-muted-foreground",
  },
  translated: {
    icon: Check,
    box: "px-0 font-normal text-muted-foreground",
    color: "",
  },
} as const;

/**
 * The state of a line or of a name (WB-20): a colour, an icon and a word, the
 * same everywhere. Never the colour alone.
 */
export function StateMark({ state, word }: { state: State; word: string }) {
  const { icon: Icon, box, color } = MARKS[state];
  return (
    <Badge variant="outline" className={cn("border-transparent", box)}>
      <Icon aria-hidden className={color} />
      {word}
    </Badge>
  );
}
