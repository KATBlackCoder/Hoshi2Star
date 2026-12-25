// What the server of hoshi2star-cli answers (src-tauri/src/cli/web/).

export type Screen =
  | "lines"
  | "toCorrect"
  | "pointedOut"
  | "names"
  | "progress";

/** What is shown, and on which game. */
export interface Target {
  projectId: string | null;
  screen: Screen;
  /** Only the lines translated without this name. */
  without?: Pick<Name, "id" | "source" | "target">;
}

export interface Session {
  key: string;
  language: "fr" | "en";
  theme: string;
  /** Actions of the terminal, named as its menu names them. */
  names: {
    everything: string;
    correct: string;
    pointedOut: string;
    /** To read the names, and to look for them. */
    names: string;
    scan: string;
    /** As on its button: without quotes. */
    export: string;
  };
  target: Target;
}

export interface Stats {
  totalSegments: number;
  untranslatedCount: number;
}

export interface Project {
  id: string;
  title: string;
  missing: boolean;
  stats: Stats;
  busy: boolean;
}

export interface Status {
  id: string;
  title: string;
  engine: string;
  sourceLang: string;
  targetLang: string;
  stats: Stats;
  busy: boolean;
  run: { done: number; total: number } | null;
  /** The one the page asked for last: under way, or how it ended. */
  export:
    | { running: true; answer: null }
    | { running: false; answer: Exported | Refused }
    | null;
  /** The game the terminal waits on, and where the work is. */
  waiting: { projectId: string; title: string; screen: Screen } | null;
  position: { segmentId: string; offset: number } | null;
  /** The choice of the user, for every game. */
  linesPerPage: number;
}

export interface Exported {
  zipPath: string;
  /** Same content as the zip it replaced. */
  unchanged: boolean;
  warnings: string[];
}

/** What the thing refused holds now, or the name already there. */
export interface Details {
  target?: string | null;
  source?: string;
}

export interface Refused {
  error: { code: string; message: string; details?: Details };
}

export interface Verdict {
  kind: "ok" | "toCorrect" | "pointedOut";
  reasons: string[];
}

export interface Line {
  id: string;
  /** Its place in the whole game, from 1. */
  number: number;
  file: string;
  speaker: string | null;
  source: string;
  target: string;
  status: string;
  verdict?: Verdict;
  /** Among the lines to correct: listed because it has no translation. */
  untranslated?: boolean;
}

export interface Lines {
  total: number;
  offset: number;
  lines: Line[];
}

export interface GameFile {
  id: string;
  name: string;
  lines: number;
}

export interface Check extends Lines {
  /** To read its other lines without checking the project again. */
  number: number;
  toCorrect: number;
  pointedOut: number;
}

export interface Neighbor {
  speaker: string | null;
  source: string;
  target: string | null;
}

export interface Around {
  previous: Neighbor[];
  following: Neighbor[];
}

export type Filter = "all" | "toCorrect" | "pointedOut" | "untranslated";

/** A name of the game, or another word of its glossary. */
export interface Name {
  id: string;
  source: string;
  target: string | null;
  /** Lines of the game that hold it. */
  lines: number;
  /** Texts of the game that hold it. */
  examples: string[];
  /** The name it holds, listed before it. */
  linkedTo?: string | null;
  /** Once corrected here, until the terminal has asked what to do: the lines
   * translated without it, and those a person may have written. */
  linesToRedo?: number;
  linesProtected?: number;
}

export interface Names {
  total: number;
  untranslated: number;
  /** Whether the names were ever looked for. */
  scanned: boolean;
  offset: number;
  terms: Name[];
  /** The first ones, `name` holding `inside`. */
  contradictions: { name: Name; inside: Name }[];
  /** How many there are. */
  contradictory: number;
  linesToRedo: number;
}
