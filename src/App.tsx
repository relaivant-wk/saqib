// App.tsx - Simplified audio testing application

import React, { useState } from 'react';
import AudioTestView from './components/AudioTestView';
import AudioRecordingView from './components/AudioRecordingView';
import './App.css';

type ViewType = 'testing' | 'recording';

export const App: React.FC = () => {
  const [currentView, setCurrentView] = useState<ViewType>('testing');

  return (
    <div className="min-h-screen bg-gray-100">
      {/* Navigation Header */}
      <header className="bg-white shadow-sm border-b">
        <div className="max-w-4xl mx-auto px-6 py-4">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Audio Framework Testing</h1>
          <nav className="flex space-x-6">
            <a
              href="#"
              onClick={(e) => { e.preventDefault(); setCurrentView('testing'); }}
              className={`text-lg font-medium transition-colors hover:underline ${
                currentView === 'testing'
                  ? 'text-blue-600 underline'
                  : 'text-gray-700 hover:text-blue-600'
              }`}
            >
              🧪 Saqib
            </a>
            <a
              href="#"
              onClick={(e) => { e.preventDefault(); setCurrentView('recording'); }}
              className={`text-lg font-medium transition-colors hover:underline ${
                currentView === 'recording'
                  ? 'text-blue-600 underline'
                  : 'text-gray-700 hover:text-blue-600'
              }`}
            >
              🦀 Cpal Rust
            </a>
          </nav>
        </div>
      </header>

      {/* Main Content */}
      <main className="max-w-4xl mx-auto p-6">
        {currentView === 'testing' && (
          <div>
            <AudioTestView />
          </div>
        )}
        
        {currentView === 'recording' && (
          <div>
            <AudioRecordingView />
          </div>
        )}
      </main>

      {/* Footer */}
      <footer className="mt-12 py-6 bg-white border-t">
        <div className="max-w-4xl mx-auto px-6 text-center text-gray-600">
          <p>Audio Framework Testing Application - Simplified Version</p>
          <p className="text-sm mt-1">
            Framework Testing: AudioCapture.framework • Recording: Browser MediaRecorder API
          </p>
        </div>
      </footer>
    </div>
  );
};