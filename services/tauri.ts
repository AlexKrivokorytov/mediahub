import { invoke } from '@tauri-apps/api/core';

// ============================================================================
// Types for API responses and requests
// ============================================================================

export type SpotifyAuthRequest = {
  client_id: string;
  client_secret: string;
  redirect_uri: string;
};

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
  spotify_client: boolean;
  shikimori: boolean;
};

// YouTube music types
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

// ============================================================================
// IPC Helper
// ============================================================================

async function call<T>(cmd: string, payload?: any): Promise<T> {
  return invoke<T>(cmd, payload ?? {});
}

// ============================================================================
// Tauri Service - All Rust backend commands
// ============================================================================

export const tauriService = {
  // Configuration
  getConfigStatus: () => call<ConfigStatus>('get_config_status'),

  // Spotify integration
  spotifyAuthenticate: (req: SpotifyAuthRequest) => call<string>('spotify_authenticate', { request: req }),
  spotifyBeginAuth: (redirect_uri?: string) => call<string>('spotify_begin_auth', { redirect_uri }),
  spotifyCompleteAuth: (code: string) => call<string>('spotify_complete_auth', { code }),
  spotifyGetPlaylists: () => call<string[]>('spotify_get_playlists'),
  spotifyGetTracks: () => call<string[]>('spotify_get_tracks'),

  // Shikimori integration (anime tracking)
  shikimoriAuthenticate: (req: ShikimoriAuthRequest) => call<string>('shikimori_authenticate', { request: req }),
  shikimoriGetAnimeList: () => call<AnimeEntry[]>('shikimori_get_anime_list'),

  // YouTube music search
  searchYoutube: (req: SearchYoutubeRequest) => call<YoutubeSearchResult>('search_youtube', { request: req }),
  playYoutubeTrack: (req: PlayYoutubeTrackRequest) => call<PlayYoutubeTrackResponse>('play_youtube_track', { request: req }),

  // Audio player
  playTrack: (track_url: string) => call<string>('play_track', { track_url }),
  pauseTrack: () => call<string>('pause_track'),
  setVolume: (volume: number) => call<string>('set_volume', { volume }),
};
