import React from 'react';
import MusicSearch from '../components/features/music/MusicSearch';

export default function MusicPage() {
  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-semibold mb-3">Music</h2>
        <p className="muted mb-4">Search and play music from YouTube</p>
      </div>

      <div className="card">
        <h3 className="text-xl font-semibold mb-4">YouTube Search</h3>
        <MusicSearch />
      </div>
    </div>
  );
}
