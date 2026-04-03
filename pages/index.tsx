import React from 'react';
import NowPlaying from "../components/common/NowPlaying";

export default function Home() {
  return (
    <div className="grid grid-cols-12 gap-4">
      <div className="col-span-12">
        <h1 className="text-2xl font-semibold mb-2">Welcome</h1>
        <p className="muted">
          Search YouTube music, play audio, and keep anime tools in one desktop app.
        </p>
      </div>
      <div className="col-span-12">
        <NowPlaying />
      </div>
    </div>
  );
}
