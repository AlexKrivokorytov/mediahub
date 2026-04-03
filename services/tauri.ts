import { invoke } from '@tauri-apps/api/core';

export type ShikimoriAuthRequest = {
  access_token: string;
};

export type AnimeEntry = {
  id: number;
  title: string;
  episodes_watched: number;
  total_episodes: number;
  status: string;
  rating?: number | null;
};

export type ConfigStatus = {
  youtube_api: boolean;
  shikimori: boolean;
};

export type YoutubeVideo = {
  id: string;
  title: string;
  channel: string;
  duration_sec?: number | null;
  thumbnail_url?: string | null;
};

export type YoutubeSearchResult = {
  videos: YoutubeVideo[];
  next_page_token?: string | null;
};

export type SearchYoutubeRequest = {
  query: string;
  max_results?: number;
};

export type PlayYoutubeTrackRequest = {
  video_id: string;
};

export type PlayYoutubeTrackResponse = {
  video_id: string;
  title: string;
  status: string;
};

async function call<T>(cmd: string, payload?: Record<string, unknown>): Promise<T> {
  return invoke<T>(cmd, payload);
}

export const tauriService = {
  getConfigStatus: () => call<ConfigStatus>('get_config_status'),

  shikimoriAuthenticate: (req: ShikimoriAuthRequest) =>
    call<string>('shikimori_authenticate', { request: req }),
  shikimoriGetAnimeList: () => call<AnimeEntry[]>('shikimori_get_anime_list'),

  searchYoutube: (req: SearchYoutubeRequest) =>
    call<YoutubeSearchResult>('search_youtube', { request: req }),
  playYoutubeTrack: (req: PlayYoutubeTrackRequest) =>
    call<PlayYoutubeTrackResponse>('play_youtube_track', { request: req }),

  playTrack: (track_url: string, volume?: number) =>
    call<string>('play_track', { track_url, volume }),
  pauseTrack: () => call<string>('pause_track'),
  setVolume: (volume: number) => call<string>('set_volume', { volume }),
};
