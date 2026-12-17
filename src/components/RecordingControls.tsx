import type { Phase } from "../types";

interface Props {
  phase: Phase;
  onStart: () => void;
  onStop: () => void;
  onPause: () => void;
  onResume: () => void;
}

export default function RecordingControls({
  phase,
  onStart,
  onStop,
  onPause,
  onResume,
}: Props) {
  const canStart = phase === "idle" || phase === "error";
  const canStop =
    phase === "recording" || phase === "paused" || phase === "countingDown";

  return (
    <section className="controls">
      {canStart && (
        <button className="btn btn-primary" onClick={onStart}>
          ● شروع ضبط
        </button>
      )}
      {phase === "recording" && (
        <button className="btn" onClick={onPause}>
          ❚❚ توقف موقت
        </button>
      )}
      {phase === "paused" && (
        <button className="btn" onClick={onResume}>
          ▶ ادامه
        </button>
      )}
      {canStop && (
        <button className="btn btn-danger" onClick={onStop}>
          ■ توقف
        </button>
      )}
    </section>
  );
}
