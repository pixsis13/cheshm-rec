import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { StatusSnapshot } from "../types";

const INITIAL: StatusSnapshot = {
  phase: "idle",
  elapsedMs: 0,
  approxBytes: 0,
  error: null,
  outputPath: null,
};

export function useRecording() {
  const [status, setStatus] = useState<StatusSnapshot>(INITIAL);
  const [countdown, setCountdown] = useState<number>(0);
  const [uiError, setUiError] = useState<string | null>(null);
  // Local clock anchor so the timer ticks smoothly between backend events.
  const anchor = useRef<{ at: number; base: number }>({ at: Date.now(), base: 0 });
  const [elapsedMs, setElapsedMs] = useState(0);

  useEffect(() => {
    invoke<StatusSnapshot>("get_status").then(setStatus).catch(() => {});
    const unsubs = [
      listen<StatusSnapshot>("recording-status", (e) => setStatus(e.payload)),
      listen<number>("countdown", (e) => setCountdown(e.payload)),
    ];
    return () => {
      unsubs.forEach((p) => p.then((off) => off()));
    };
  }, []);

  useEffect(() => {
    anchor.current = { at: Date.now(), base: status.elapsedMs };
    setElapsedMs(status.elapsedMs);
    if (status.phase !== "recording") return;
    const id = setInterval(() => {
      setElapsedMs(anchor.current.base + (Date.now() - anchor.current.at));
    }, 250);
    return () => clearInterval(id);
  }, [status]);

  const call = useCallback(async (cmd: string) => {
    setUiError(null);
    try {
      await invoke(cmd);
    } catch (e) {
      setUiError(String(e));
    }
  }, []);

  return {
    status,
    elapsedMs,
    countdown,
    uiError,
    start: () => call("start_recording"),
    stop: () => call("stop_recording"),
    pause: () => call("pause_recording"),
    resume: () => call("resume_recording"),
  };
}
