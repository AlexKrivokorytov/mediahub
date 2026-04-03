import React, { useEffect, useState } from 'react';
import type { NextPage } from 'next';
import { ConfigStatus, tauriService } from '../services/tauri';

const SettingsPage: NextPage = () => {
  const [status, setStatus] = useState<ConfigStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;

    tauriService
      .getConfigStatus()
      .then((nextStatus) => {
        if (!cancelled) {
          setStatus(nextStatus);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : String(err));
        }
      })
      .finally(() => {
        if (!cancelled) {
          setLoading(false);
        }
      });

    return () => {
      cancelled = true;
    };
  }, []);

  const integrations = [
    {
      name: 'YouTube API',
      description: 'Required for YouTube search results.',
      configured: status?.youtube_api ?? false,
      hint: 'Set YOUTUBE_API_KEY in .env',
    },
    {
      name: 'Shikimori Token',
      description: 'Optional token for anime-related features.',
      configured: status?.shikimori ?? false,
      hint: 'Set SHIKIMORI_TOKEN in .env',
    },
  ];

  return (
    <div className="w-full max-w-4xl mx-auto px-4 py-6">
      <h1 className="text-3xl font-bold mb-8">Settings</h1>

      <div className="space-y-6">
        <div className="card">
          <h2 className="text-xl font-semibold mb-4">Integrations</h2>
          <p className="text-mh-muted mb-6">
            Current environment-backed services for this app.
          </p>

          {loading && <p className="muted">Checking integration status...</p>}
          {error && <p className="text-red-500">{error}</p>}

          {!loading && !error && (
            <div className="grid grid-cols-1 gap-4">
              {integrations.map((integration) => (
                <div
                  key={integration.name}
                  className="border border-mh-border rounded-lg p-4"
                >
                  <div className="flex items-center justify-between gap-4">
                    <div>
                      <h3 className="font-medium text-lg">{integration.name}</h3>
                      <p className="text-sm text-mh-muted">{integration.description}</p>
                    </div>
                    <div className="flex items-center gap-2">
                      <div
                        className={[
                          'w-3 h-3 rounded-full',
                          integration.configured ? 'bg-green-500' : 'bg-amber-500',
                        ].join(' ')}
                      />
                      <span
                        className={[
                          'text-sm',
                          integration.configured ? 'text-green-400' : 'text-amber-300',
                        ].join(' ')}
                      >
                        {integration.configured ? 'Configured' : 'Missing'}
                      </span>
                    </div>
                  </div>
                  <p className="text-xs text-mh-muted mt-2">{integration.hint}</p>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="card">
          <h2 className="text-xl font-semibold mb-4">Application</h2>
          <div className="space-y-4">
            <div className="flex items-center justify-between pb-4 border-b border-mh-border">
              <div>
                <p className="font-medium">Theme</p>
                <p className="text-sm text-mh-muted">Dark mode (system default)</p>
              </div>
              <span className="text-muted">Enabled</span>
            </div>
            <div className="flex items-center justify-between pb-4 border-b border-mh-border">
              <div>
                <p className="font-medium">Audio cache</p>
                <p className="text-sm text-mh-muted">Temporary files used during playback</p>
              </div>
              <span className="text-muted">Managed automatically</span>
            </div>
            <div className="flex items-center justify-between">
              <div>
                <p className="font-medium">Version</p>
                <p className="text-sm text-mh-muted">Media Hub 0.1.0</p>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};

export default SettingsPage;
