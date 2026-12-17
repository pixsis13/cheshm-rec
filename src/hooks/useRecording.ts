import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { StatusSnapshot } from "../types";

const INITIAL: StatusSnapshot = {
  phase: "idle", elapsedMs: 0, approxBytes: 0, error: null, outputPath: null,
};

export function useRecording() {
  const [status, setStatus] = useState<StatusSnapshot>(INITIAL);
  const [countdown, setCountdown] = useState(0);
  const [uiError, setUiError] = useState<string | null>(null);
  const [savedPath, setSavedPath] = useState<string | null>(null);
  const [outputDirectory, setOutputDirectory] = useState(
    () => localStorage.getItem("cheshm-output-directory") ?? "",
  );
  const recorder = useRef<MediaRecorder | null>(null);
  const stream = useRef<MediaStream | null>(null);
  const chunks = useRef<BlobPart[]>([]);
  const savePromise = useRef<Promise<void> | null>(null);
  const anchor = useRef({ at: Date.now(), base: 0 });
  const [elapsedMs, setElapsedMs] = useState(0);

  useEffect(() => {
    invoke<StatusSnapshot>("get_status").then(setStatus).catch(() => {});
    const unsubs = [
      listen<StatusSnapshot>("recording-status", e => setStatus(e.payload)),
      listen<number>("countdown", e => {
        setCountdown(e.payload);
        if (e.payload === 0 && recorder.current?.state === "inactive") {
          try { recorder.current.start(1000); }
          catch (error) { setUiError(String(error)); }
        }
      }),
    ];
    return () => {
      unsubs.forEach(p => p.then(off => off()));
      stream.current?.getTracks().forEach(track => track.stop());
    };
  }, []);

  useEffect(() => {
    anchor.current = { at: Date.now(), base: status.elapsedMs };
    setElapsedMs(status.elapsedMs);
    if (status.phase !== "recording") return;
    const id = window.setInterval(() => {
      setElapsedMs(anchor.current.base + Date.now() - anchor.current.at);
    }, 250);
    return () => window.clearInterval(id);
  }, [status]);

  const setDirectory = useCallback((value: string) => {
    setOutputDirectory(value);
    localStorage.setItem("cheshm-output-directory", value);
  }, []);

  const start = useCallback(async () => {
    setUiError(null); setSavedPath(null); chunks.current = [];
    try {
      if (!navigator.mediaDevices?.getDisplayMedia) {
        throw new Error("ضبط صفحه در این نسخه از محیط اجرا پشتیبانی نمی‌شود.");
      }
      const media = await navigator.mediaDevices.getDisplayMedia({
        video: { frameRate: { ideal: 30, max: 60 } },
        audio: true,
      });
      stream.current = media;
      media.getVideoTracks()[0]?.addEventListener("ended", () => {
        if (recorder.current && recorder.current.state !== "inactive") recorder.current.stop();
        void invoke("stop_recording").catch(() => {});
      });
      const mimeType = ["video/webm;codecs=vp9,opus", "video/webm;codecs=vp8,opus", "video/webm"]
        .find(type => MediaRecorder.isTypeSupported(type));
      recorder.current = new MediaRecorder(media, mimeType ? { mimeType } : undefined);
      recorder.current.ondataavailable = event => {
        if (event.data.size) chunks.current.push(event.data);
      };
      recorder.current.onerror = event => setUiError(String(event));
      recorder.current.onstop = () => {
        const blob = new Blob(chunks.current, { type: recorder.current?.mimeType || "video/webm" });
        savePromise.current = (async () => {
          try {
            const bytes = Array.from(new Uint8Array(await blob.arrayBuffer()));
            const path = await invoke<string>("save_recording", {
              data: bytes,
              directory: outputDirectory.trim() || null,
            });
            setSavedPath(path);
          } catch (error) { setUiError(String(error)); }
          finally {
            stream.current?.getTracks().forEach(track => track.stop());
            stream.current = null; recorder.current = null;
          }
        })();
      };
      await invoke("start_recording");
    } catch (error) {
      stream.current?.getTracks().forEach(track => track.stop());
      stream.current = null; recorder.current = null;
      setUiError(String(error));
    }
  }, [outputDirectory]);

  const stop = useCallback(async () => {
    try {
      if (recorder.current && recorder.current.state !== "inactive") {
        recorder.current.stop();
      } else {
        stream.current?.getTracks().forEach(track => track.stop());
        stream.current = null;
        recorder.current = null;
      }
      await invoke("stop_recording");
    } catch (error) { setUiError(String(error)); }
  }, []);

  const pause = useCallback(async () => {
    try {
      if (recorder.current?.state === "recording") recorder.current.pause();
      await invoke("pause_recording");
    } catch (error) { setUiError(String(error)); }
  }, []);

  const resume = useCallback(async () => {
    try {
      if (recorder.current?.state === "paused") recorder.current.resume();
      await invoke("resume_recording");
    } catch (error) { setUiError(String(error)); }
  }, []);

  return { status, elapsedMs, countdown, uiError, savedPath, outputDirectory, setDirectory,
    start, stop, pause, resume };
}
