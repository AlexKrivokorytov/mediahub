import { invoke } from '@tauri-apps/api/core';

export type Video = {
  id: string;
  title: string;
  channel: string;
  duration_sec: number | null;
};

export type ToolStatus = {
  yt_dlp: boolean;
  ffmpeg: boolean;
};

export const tauriService = {
  searchYoutube: (query: string) => invoke<Video[]>('search_youtube', { query }),
  playYoutubeTrack: (videoId: string) => invoke<void>('play_youtube_track', { videoId }),
  playUrl: (url: string) => invoke<void>('play_url', { url }),
  pause: () => invoke<void>('pause'),
  resume: () => invoke<void>('resume'),
  setVolume: (volume: number) => invoke<void>('set_volume', { volume }),
  toolStatus: () => invoke<ToolStatus>('tool_status'),
};
