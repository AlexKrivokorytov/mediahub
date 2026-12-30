import React, { useEffect, useState } from 'react';
import { tauriService, ToolStatus } from '../services/tauri';

const tools = [
  { key: 'yt_dlp', name: 'yt-dlp', purpose: 'Searches YouTube and downloads audio' },
  { key: 'ffmpeg', name: 'ffmpeg', purpose: 'Converts downloaded audio to MP3' },
] as const;

export default function SettingsPage() {
  const [status, setStatus] = useState<ToolStatus | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    tauriService
      .toolStatus()
      .then(setStatus)
      .catch((e) => setError(String(e)));
  }, []);

  return (
    <section className="card space-y-3">
      <h2 className="text-xl font-semibold">Required tools</h2>
      {error && <p className="text-red-400">{error}</p>}
      {!status && !error && <p className="muted">Checking...</p>}
      {status &&
        tools.map((tool) => (
          <div key={tool.key} className="flex items-center justify-between">
            <div>
              <p className="font-medium">{tool.name}</p>
              <p className="text-sm muted">{tool.purpose}</p>
            </div>
            <span className={status[tool.key] ? 'text-green-400' : 'text-amber-300'}>
              {status[tool.key] ? 'Installed' : 'Not found on PATH'}
            </span>
          </div>
        ))}
    </section>
  );
}
