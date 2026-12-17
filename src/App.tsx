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

      <StatusBar status={r.status} elapsedMs={r.elapsedMs} countdown={r.countdown} />

      <section className="settings">
        <label htmlFor="output-directory">مسیر ذخیره‌سازی (خالی = Videos/Cheshm)</label>
        <input id="output-directory" dir="ltr" value={r.outputDirectory}
          onChange={e => r.setDirectory(e.target.value)}
          placeholder="مثلاً C:\\Users\\User\\Videos\\MyRecordings" />
      </section>

      <RecordingControls phase={r.status.phase} onStart={r.start} onStop={r.stop}
        onPause={r.pause} onResume={r.resume} />

      {r.savedPath && <div className="saved" dir="ltr">ذخیره شد: {r.savedPath}</div>}
      {message && <div className="error">{message}</div>}
    </main>
  );
}
