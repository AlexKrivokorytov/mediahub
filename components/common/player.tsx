import React, { createContext, useContext, useEffect, useState } from 'react';
import { Loader, Pause, Play, Volume2 } from 'lucide-react';
import { tauriService } from '../../services/tauri';

type Player = {
  loading: boolean;
  error: string | null;
  start: (title: string, load: () => Promise<void>) => Promise<void>;
};

const PlayerContext = createContext<Player | null>(null);

export function usePlayer() {
  const player = useContext(PlayerContext);
  if (!player) throw new Error('usePlayer must be used inside PlayerProvider');
  return player;
}

/** Keeps the playback state and the player bar alive while the user switches pages. */
export function PlayerProvider({ children }: { children: React.ReactNode }) {
  const [title, setTitle] = useState<string | null>(null);
  const [playing, setPlaying] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [volume, setVolume] = useState(0.5);

  useEffect(() => {
    const saved = Number(localStorage.getItem('player.volume') ?? NaN);
    if (saved >= 0 && saved <= 1) {
      setVolume(saved);
      tauriService.setVolume(saved).catch(() => {});
    }
  }, []);

  const start = async (nextTitle: string, load: () => Promise<void>) => {
    setLoading(true);
    setError(null);
    try {
      await load();
      setTitle(nextTitle);
      setPlaying(true);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const toggle = async () => {
    await (playing ? tauriService.pause() : tauriService.resume());
    setPlaying(!playing);
  };

  const changeVolume = (value: number) => {
    setVolume(value);
    localStorage.setItem('player.volume', String(value));
    tauriService.setVolume(value).catch((e) => setError(String(e)));
  };

  return (
    <PlayerContext.Provider value={{ loading, error, start }}>
      {children}
      <footer className="fixed bottom-0 inset-x-0 border-t border-mh-border bg-mh-surface">
        <div className="container-mh py-3 flex items-center gap-4">
          <button
            className="btn btn-primary"
            onClick={toggle}
            disabled={!title || loading}
            aria-label={playing ? 'Pause' : 'Resume'}
          >
            {loading ? (
              <Loader size={16} className="animate-spin" />
            ) : playing ? (
              <Pause size={16} />
            ) : (
              <Play size={16} />
            )}
          </button>
          <div className="flex-1 min-w-0 truncate">
            {loading ? 'Loading audio...' : (title ?? 'Nothing is playing')}
          </div>
          <Volume2 size={16} />
          <input
            className="w-40 accent-mh-purple"
            type="range"
            min={0}
            max={1}
            step={0.01}
            value={volume}
            aria-label="Volume"
            onChange={(e) => changeVolume(Number(e.target.value))}
          />
        </div>
      </footer>
    </PlayerContext.Provider>
  );
}
