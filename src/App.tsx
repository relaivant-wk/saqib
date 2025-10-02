// App.tsx - Main application component

import React, { useState, useEffect } from 'react';
import { DemoConfigurationView } from './components/DemoConfigurationView';
import { CompactDemoView } from './components/CompactDemoView';
import { InMeetingView } from './components/InMeetingView';
import { TranscriptView } from './components/TranscriptView';
import { PlaceholderView } from './components/PlaceholderView';
import { TauriService } from './services/tauriService';
import { StateInfo, DemoState } from './types';

export const App: React.FC = () => {
  const [currentState, setCurrentState] = useState<DemoState>("DemoConfiguration");
  const [stateInfo, setStateInfo] = useState<StateInfo | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [isCompactView, setIsCompactView] = useState(false);

  // Check if we're in compact mode based on URL path
  useEffect(() => {
    const path = window.location.pathname;
    setIsCompactView(path === '/compact' || path.startsWith('/in-meeting'));
  }, []);

  // Load current state on mount
  useEffect(() => {
    const loadCurrentState = async () => {
      try {
        const info = await TauriService.getDemoState();
        setStateInfo(info);
        setCurrentState(info.current_state);
        
        // Preload Whisper model in background for fast meeting start
        console.log('🚀 Starting Whisper model preload...');
        TauriService.preloadWhisperModel()
          .then(() => console.log('✅ Whisper model preloaded successfully'))
          .catch((error: any) => console.warn('⚠️ Failed to preload Whisper model:', error));
          
      } catch (error) {
        console.error('Failed to load demo state:', error);
      } finally {
        setIsLoading(false);
      }
    };

    loadCurrentState();
  }, []);

  // Handle configuration completion
  const handleConfigurationComplete = async () => {
    try {
      const info = await TauriService.getDemoState();
      setStateInfo(info);
      setCurrentState(info.current_state);
    } catch (error) {
      console.error('Failed to update state after configuration:', error);
    }
  };

  // Handle state refresh
  const refreshState = async () => {
    try {
      const info = await TauriService.getDemoState();
      setStateInfo(info);
      setCurrentState(info.current_state);
    } catch (error) {
      console.error('Failed to refresh state:', error);
    }
  };

  if (isLoading) {
    return (
      <div style={{ 
        display: 'flex', 
        justifyContent: 'center', 
        alignItems: 'center', 
        height: '100vh',
        fontFamily: 'system-ui, -apple-system, sans-serif'
      }}>
        <h2>Loading Relaivant Demo...</h2>
      </div>
    );
  }

  // Render current state view
  const renderCurrentView = () => {
    switch (currentState) {
      case "DemoConfiguration":
        return (
          <DemoConfigurationView 
            onConfigurationComplete={handleConfigurationComplete}
          />
        );

      case "Default":
        return (
          <div style={{ 
            padding: '20px', 
            textAlign: 'center',
            fontFamily: 'system-ui, -apple-system, sans-serif'
          }}>
            <h1>Relaivant Demo Ready</h1>
            <p>Demo is configured and ready. Meeting detection will automatically trigger the demo flow.</p>
            
            {stateInfo && (
              <div style={{ 
                marginTop: '20px',
                padding: '15px',
                backgroundColor: '#f8f9fa',
                border: '1px solid #dee2e6',
                borderRadius: '4px',
                display: 'inline-block'
              }}>
                <h3>Current Status:</h3>
                <p><strong>State:</strong> {stateInfo.current_state}</p>
                <p><strong>Demo Configured:</strong> {stateInfo.demo_configured ? 'Yes' : 'No'}</p>
                <p><strong>Meeting Active:</strong> {stateInfo.meeting_active ? 'Yes' : 'No'}</p>
              </div>
            )}

            <div style={{ marginTop: '20px' }}>
              <button
                onClick={refreshState}
                style={{
                  padding: '10px 20px',
                  backgroundColor: '#007bff',
                  color: 'white',
                  border: 'none',
                  borderRadius: '4px',
                  marginRight: '10px',
                  cursor: 'pointer'
                }}
              >
                Refresh State
              </button>
              
              <button
                onClick={async () => {
                  await TauriService.newDemoConfiguration();
                  await refreshState();
                }}
                style={{
                  padding: '10px 20px',
                  backgroundColor: '#6c757d',
                  color: 'white',
                  border: 'none',
                  borderRadius: '4px',
                  cursor: 'pointer'
                }}
              >
                New Configuration
              </button>
            </div>
          </div>
        );

      case "PreMeeting":
        return (
          <div style={{ padding: '20px', textAlign: 'center' }}>
            <h1>Pre-Meeting Preparation</h1>
            <p>Customer context and meeting preparation view</p>
            <button onClick={refreshState}>Refresh State</button>
          </div>
        );

      case "InMeeting":
        return (
          <div style={{ padding: '20px', textAlign: 'center' }}>
            <h1>In-Meeting Mode</h1>
            <p>Real-time transcription and AI recommendations</p>
            <button onClick={refreshState}>Refresh State</button>
          </div>
        );

      case "PostMeetingWaitingUser":
        return (
          <div style={{ padding: '20px', textAlign: 'center' }}>
            <h1>Meeting Complete</h1>
            <p>Click to view meeting analysis</p>
            <button onClick={refreshState}>Refresh State</button>
          </div>
        );

      case "PostMeetingReview":
        return (
          <div style={{ padding: '20px', textAlign: 'center' }}>
            <h1>Post-Meeting Review</h1>
            <p>Full-screen meeting analysis and insights</p>
            <button onClick={refreshState}>Refresh State</button>
          </div>
        );

      default:
        return (
          <div style={{ padding: '20px', textAlign: 'center' }}>
            <h1>Unknown State</h1>
            <p>Current state: {currentState}</p>
            <button onClick={refreshState}>Refresh State</button>
          </div>
        );
    }
  };

  const renderInMeetingRoute = () => {
    const path = window.location.pathname;
    
    switch (path) {
      case '/in-meeting/transcript':
        return <TranscriptView />;
      case '/in-meeting/recommendation':
        return <PlaceholderView 
          title="AI Recommendations" 
          description="Real-time AI-powered meeting recommendations and insights"
          icon="🤖"
        />;
      case '/in-meeting/analytics':
        return <PlaceholderView 
          title="Meeting Analytics" 
          description="Live meeting performance metrics and engagement analysis"
          icon="📊"
        />;
      case '/in-meeting/sentiment':
        return <PlaceholderView 
          title="Sentiment Analysis" 
          description="Real-time sentiment tracking and emotional intelligence insights"
          icon="😊"
        />;
      default:
        return <InMeetingView />;
    }
  };

  return (
    <div style={{ minHeight: '100vh', backgroundColor: '#f8f9fa' }}>
      {isCompactView ? (
        window.location.pathname.startsWith('/in-meeting') ? (
          renderInMeetingRoute()
        ) : (
          <CompactDemoView />
        )
      ) : (
        renderCurrentView()
      )}
    </div>
  );
};

export default App;
