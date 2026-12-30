import type { AppProps } from 'next/app';
import '../styles/globals.css';
import { AppShell } from '../components/layout/AppShell';
import { PlayerProvider } from '../components/common/player';

export default function MyApp({ Component, pageProps }: AppProps) {
  return (
    <PlayerProvider>
      <AppShell>
        <Component {...pageProps} />
      </AppShell>
    </PlayerProvider>
  );
}
