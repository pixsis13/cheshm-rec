import { PHASE_LABEL, type StatusSnapshot } from "../types";

function fmtTime(ms: number): string {
  const s = Math.floor(ms / 1000);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  const p = (n: number) => String(n).padStart(2, "0");
  return `${p(h)}:${p(m)}:${p(sec)}`;
}

function fmtSize(bytes: number): string {
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  if (bytes < 1024 ** 3) return `${(bytes / 1024 ** 2).toFixed(1)} MB`;
  return `${(bytes / 1024 ** 3).toFixed(2)} GB`;
}

interface Props {
  status: StatusSnapshot;
  elapsedMs: number;
  countdown: number;
}

export default function StatusBar({ status, elapsedMs, countdown }: Props) {
  const counting = status.phase === "countingDown" && countdown > 0;
  return (
    <section className="status">
      <div className={`badge badge-${status.phase}`}>
        <span className="dot" />
        {PHASE_LABEL[status.phase]}
      </div>
      <div className="timer" dir="ltr">
        {counting ? countdown : fmtTime(elapsedMs)}
      </div>
      <div className="size">حجم تقریبی: {fmtSize(status.approxBytes)}</div>
    </section>
  );
}
