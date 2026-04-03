import React, { useState } from 'react';
import { tauriService, YoutubeVideo, YoutubeSearchResult } from '../../../services/tauri';
import { Search, Play, AlertCircle, Loader } from 'lucide-react';

export default function MusicSearch() {
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<YoutubeVideo[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [playing, setPlaying] = useState<string | null>(null);

  const handleSearch = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!query.trim()) {
      setError('Please enter a search query');
      return;
    }

    setLoading(true);
    setError(null);
    setResults([]);
    setPlaying(null);

    try {
      const response: YoutubeSearchResult = await tauriService.searchYoutube({
        query: query.trim(),
        max_results: 10,
      });
      setResults(response.videos);
      if (response.videos.length === 0) {
        setError('No videos found. Try a different search.');
      }
    } catch (e: unknown) {
      const errorMsg = e instanceof Error ? e.message : String(e);
      setError(errorMsg);
      console.error('Search error:', errorMsg);
    } finally {
      setLoading(false);
    }
  };

  const handlePlay = async (video: YoutubeVideo) => {
    setPlaying(video.id);
    setError(null);
    try {
      const response = await tauriService.playYoutubeTrack({ video_id: video.id });
      console.log('Playing:', response);
    } catch (e: unknown) {
      const errorMsg = e instanceof Error ? e.message : String(e);
      setError(`Failed to play: ${errorMsg}`);
      console.error('Play error:', errorMsg);
    } finally {
      setPlaying(null);
    }
  };

  return (
    <div className="w-full space-y-4">
      {/* Search form */}
      <form onSubmit={handleSearch} className="card">
        <div className="flex gap-2">
          <div className="flex-1">
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Search YouTube music..."
              className="input w-full"
              disabled={loading}
            />
          </div>
          <button
            type="submit"
            className="btn btn-primary px-4 flex items-center gap-2"
            disabled={loading}
          >
            <Search size={16} />
            {loading ? 'Searching...' : 'Search'}
          </button>
        </div>
      </form>

      {/* Error message */}
      {error && (
        <div className="card border border-red-200 bg-red-50">
          <div className="flex gap-2">
            <AlertCircle size={20} className="text-red-600 flex-shrink-0" />
            <div>
              <h4 className="font-semibold text-red-900">Error</h4>
              <p className="text-red-700">{error}</p>
            </div>
          </div>
        </div>
      )}

      {/* Loading state */}
      {loading && (
        <div className="card flex items-center justify-center gap-3 py-8">
          <Loader size={20} className="animate-spin" />
          <p className="muted">Searching YouTube...</p>
        </div>
      )}

      {/* Results */}
      {!loading && results.length > 0 && (
        <div className="space-y-2">
          <h3 className="text-sm font-semibold text-muted">
            Found {results.length} video{results.length !== 1 ? 's' : ''}
          </h3>
          <div className="space-y-2">
            {results.map((video) => (
              <div
                key={video.id}
                className="card hover:bg-mh-surface/80 transition-colors flex items-start gap-3"
              >
                {/* Thumbnail */}
                {video.thumbnail_url && (
                  <img
                    src={video.thumbnail_url}
                    alt={video.title}
                    className="w-20 h-12 object-cover rounded flex-shrink-0"
                  />
                )}

                {/* Video info */}
                <div className="flex-1 min-w-0">
                  <h4 className="font-semibold line-clamp-2">{video.title}</h4>
                  <p className="text-sm muted line-clamp-1">{video.channel}</p>
                  {video.duration_sec && (
                    <p className="text-xs muted mt-1">
                      {Math.floor(video.duration_sec / 60)}:
                      {String(video.duration_sec % 60).padStart(2, '0')}
                    </p>
                  )}
                </div>

                {/* Play button */}
                <button
                  onClick={() => handlePlay(video)}
                  disabled={playing === video.id}
                  className="btn btn-primary px-3 flex-shrink-0"
                  title="Play this track"
                >
                  {playing === video.id ? (
                    <Loader size={16} className="animate-spin" />
                  ) : (
                    <Play size={16} />
                  )}
                </button>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Empty state */}
      {!loading && results.length === 0 && !error && query && (
        <div className="card text-center py-8">
          <Search size={32} className="mx-auto mb-2 muted" />
          <p className="muted">Enter a search term and click Search</p>
        </div>
      )}
    </div>
  );
}
