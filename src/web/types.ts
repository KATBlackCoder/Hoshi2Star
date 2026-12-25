// What the server of hoshi2star-cli answers (src-tauri/src/cli/web/).

export type Screen = "lines" | "toCorrect" | "pointedOut" | "progress";

export interface Session {
  key: string;
  language: "fr" | "en";
  theme: string;
  /** Actions of the terminal, named as its menu names them. */
  names: { everything: string; correct: string; pointedOut: string };
  target: { projectId: string | null; screen: Screen };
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
  /** The game "Do everything" waits on, in the terminal. */
  waiting: { projectId: string; title: string } | null;
  position: { segmentId: string; offset: number } | null;
  /** The choice of the user, for every game. */
  linesPerPage: number;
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
