import RecordingControls from "./components/RecordingControls";
import StatusBar from "./components/StatusBar";
import { useRecording } from "./hooks/useRecording";

export default function App() {
  const r = useRecording();
  const message = r.uiError ?? r.status.error;

  return (
    <main className="app">
      <header>
        <h1>چشم</h1>
        <p>ضبط سریع و سبک صفحه‌نمایش</p>
      </header>

      <StatusBar
        status={r.status}
        elapsedMs={r.elapsedMs}
        countdown={r.countdown}
      />

      <RecordingControls
        phase={r.status.phase}
        onStart={r.start}
        onStop={r.stop}
        onPause={r.pause}
        onResume={r.resume}
      />

      {message && <div className="error">{message}</div>}
    </main>
  );
}
