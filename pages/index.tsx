import React, { useState } from 'react';
import { Play, Search } from 'lucide-react';
import { tauriService, Video } from '../services/tauri';
import { usePlayer } from '../components/common/player';

function formatDuration(seconds: number) {
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
}

export default function MusicPage() {
  const player = usePlayer();
  const [query, setQuery] = useState('');
  const [videos, setVideos] = useState<Video[] | null>(null);
  const [searching, setSearching] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [url, setUrl] = useState('');

  const search = async (event: React.FormEvent) => {
    event.preventDefault();
    if (!query.trim()) return;
    setSearching(true);
    setError(null);
    try {
      setVideos(await tauriService.searchYoutube(query));
    } catch (e) {
      setError(String(e));
      setVideos(null);
    } finally {
      setSearching(false);
    }
  };

  const playLink = (event: React.FormEvent) => {
    event.preventDefault();
    if (url.trim()) player.start(url, () => tauriService.playUrl(url.trim()));
  };

  const message = error ?? player.error;

  return (
    <div className="space-y-4">
      <form onSubmit={search} className="card flex gap-2">
        <input
          className="input"
          placeholder="Search YouTube music..."
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <button className="btn btn-primary" disabled={searching}>
          <Search size={16} />
          {searching ? 'Searching...' : 'Search'}
        </button>
      </form>

      <form onSubmit={playLink} className="card flex gap-2">
        <input
          className="input"
          placeholder="...or paste a direct link to an audio file"
          value={url}
          onChange={(e) => setUrl(e.target.value)}
        />
        <button className="btn" disabled={player.loading}>
          <Play size={16} />
          Play
        </button>
      </form>

      {message && (
        <p role="alert" className="card text-red-400">
          {message}
        </p>
      )}
      {videos?.length === 0 && <p className="muted">No videos found.</p>}

      <ul className="space-y-2">
        {videos?.map((video) => (
          <li key={video.id} className="card flex items-center gap-3">
            <img
              src={`https://i.ytimg.com/vi/${video.id}/default.jpg`}
              alt=""
              className="w-20 h-12 object-cover rounded"
            />
            <div className="flex-1 min-w-0">
              <p className="font-semibold truncate">{video.title}</p>
              <p className="text-sm muted truncate">
                {video.channel}
                {video.duration_sec !== null && ` · ${formatDuration(video.duration_sec)}`}
              </p>
            </div>
            <button
              className="btn btn-primary"
              disabled={player.loading}
              onClick={() =>
                player.start(video.title, () => tauriService.playYoutubeTrack(video.id))
              }
              aria-label={`Play ${video.title}`}
            >
              <Play size={16} />
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
