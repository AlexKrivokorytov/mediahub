import React, { useState } from 'react';
import type { NextPage } from 'next';
import { AppShell } from '../components/layout/AppShell';

const SettingsPage: NextPage = () => {
  const [selectedService, setSelectedService] = useState<string | null>(null);

  return (
    <AppShell>
      <div className="w-full max-w-4xl mx-auto px-4 py-6">
        <h1 className="text-3xl font-bold mb-8">Settings</h1>

        {/* Service Authentication Section */}
        <div className="space-y-6">
          <div className="card">
            <h2 className="text-xl font-semibold mb-4">Services & Integrations</h2>
            <p className="text-mh-muted mb-6">Connect your accounts to enable features</p>

            <div className="grid grid-cols-1 gap-4">
              {/* YouTube Settings */}
              <div className="border border-mh-border rounded-lg p-4 hover:border-mh-purple/50 transition">
                <div className="flex items-center justify-between">
                  <div>
                    <h3 className="font-medium text-lg">YouTube</h3>
                    <p className="text-sm text-mh-muted">Music search and playback</p>
                  </div>
                  <div className="flex items-center gap-2">
                    <div className="w-3 h-3 rounded-full bg-green-500"></div>
                    <span className="text-sm text-green-400">Connected</span>
                  </div>
                </div>
                <p className="text-xs text-mh-muted mt-2">API Key configured in environment</p>
              </div>

              {/* Spotify Settings */}
              <div className="border border-mh-border rounded-lg p-4 opacity-50">
                <div className="flex items-center justify-between">
                  <div>
                    <h3 className="font-medium text-lg">Spotify</h3>
                    <p className="text-sm text-mh-muted">Coming soon</p>
                  </div>
                  <button className="btn">Connect</button>
                </div>
              </div>

              {/* Discord Settings */}
              <div className="border border-mh-border rounded-lg p-4 opacity-50">
                <div className="flex items-center justify-between">
                  <div>
                    <h3 className="font-medium text-lg">Discord</h3>
                    <p className="text-sm text-mh-muted">Coming soon</p>
                  </div>
                  <button className="btn">Connect</button>
                </div>
              </div>

              {/* ShikiMori Settings */}
              <div className="border border-mh-border rounded-lg p-4 opacity-50">
                <div className="flex items-center justify-between">
                  <div>
                    <h3 className="font-medium text-lg">Anime Tracker</h3>
                    <p className="text-sm text-mh-muted">Coming soon</p>
                  </div>
                  <button className="btn">Connect</button>
                </div>
              </div>
            </div>
          </div>

          {/* Application Settings */}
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
                  <p className="font-medium">Cache Size</p>
                  <p className="text-sm text-mh-muted">Temporary files and metadata</p>
                </div>
                <button className="btn text-sm">Clear</button>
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
    </AppShell>
  );
};

export default SettingsPage;
