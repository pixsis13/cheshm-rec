export type Phase =
  | "idle"
  | "countingDown"
  | "recording"
  | "paused"
  | "stopping"
  | "error";

export interface StatusSnapshot {
  phase: Phase;
  elapsedMs: number;
  approxBytes: number;
  error: string | null;
  outputPath: string | null;
}

export const PHASE_LABEL: Record<Phase, string> = {
  idle: "آماده",
  countingDown: "شمارش معکوس",
  recording: "در حال ضبط",
  paused: "متوقف موقت",
  stopping: "در حال توقف",
  error: "خطا",
};
