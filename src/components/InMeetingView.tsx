// InMeetingView.tsx - In-meeting dashboard with buttons that open new windows

import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface InMeetingViewProps {}

export const InMeetingView: React.FC<InMeetingViewProps> = () => {
  const [currentTime, setCurrentTime] = useState(new Date().toLocaleTimeString());

  useEffect(() => {
    const interval = setInterval(() => {
      setCurrentTime(new Date().toLocaleTimeString());
    }, 1000);

    return () => clearInterval(interval);
  }, []);

  // Handle opening new windows using Tauri commands
  const openTranscript = async () => {
    try {
      await invoke('open_transcript_window');
    } catch (error) {
      console.error('Failed to open transcript window:', error);
    }
  };

  const openRecommendation = async () => {
    try {
      await invoke('open_recommendation_window');
    } catch (error) {
      console.error('Failed to open recommendation window:', error);
    }
  };

  const openAnalytics = async () => {
    try {
      await invoke('open_analytics_window');
    } catch (error) {
      console.error('Failed to open analytics window:', error);
    }
  };

  const openSentiment = async () => {
    try {
      await invoke('open_sentiment_window');
    } catch (error) {
      console.error('Failed to open sentiment window:', error);
    }
  };

  const endMeeting = async () => {
    try {
      // Transition to post-meeting state and open compact window
      await invoke('end_meeting_transition');
    } catch (error) {
      console.error('Failed to end meeting:', error);
    }
  };

  return (
    <div style={{ minHeight: '100vh', background: 'linear-gradient(135deg, #667eea 0%, #764ba2 100%)', padding: '16px' }}>
      <div style={{ maxWidth: '400px', margin: '0 auto' }}>
        {/* Header */}
        <div style={{ 
          background: 'white', 
          borderRadius: '8px', 
          boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
          padding: '20px', 
          marginBottom: '20px' 
        }}>
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <div>
              <h1 style={{ margin: '0 0 8px 0', fontSize: '24px', fontWeight: 'bold', color: '#1f2937' }}>Meeting in Progress</h1>
              <p style={{ margin: 0, color: '#6b7280' }}>Real-time meeting insights and tools</p>
            </div>
            <div style={{ textAlign: 'right' }}>
              <div style={{ fontSize: '18px', fontWeight: '600', color: '#6366f1' }}>{currentTime}</div>
              <div style={{ fontSize: '14px', color: '#6b7280' }}>Meeting Active</div>
            </div>
          </div>
        </div>

        {/* Dashboard */}
        <div style={{ display: 'grid', gap: '16px', gridTemplateColumns: '1fr' }}>
          {/* Transcript */}
          <button 
            onClick={openTranscript}
            style={{ 
              background: 'white', 
              border: 'none', 
              borderRadius: '8px', 
              boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
              padding: '16px', 
              cursor: 'pointer',
              transition: 'all 0.2s ease',
              textAlign: 'left'
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.boxShadow = '0 8px 12px rgba(0, 0, 0, 0.15)';
              e.currentTarget.style.transform = 'translateY(-2px)';
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.boxShadow = '0 4px 6px rgba(0, 0, 0, 0.1)';
              e.currentTarget.style.transform = 'translateY(0)';
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              <div style={{ background: '#dbeafe', padding: '8px', borderRadius: '8px' }}>
                📝
              </div>
              <div>
                <h2 style={{ margin: '0 0 4px 0', fontSize: '18px', fontWeight: '600', color: '#1f2937' }}>Transcript</h2>
                <p style={{ margin: 0, fontSize: '14px', color: '#6b7280' }}>Real-time conversation transcript with audio recording</p>
              </div>
            </div>
          </button>

          {/* Recommendation */}
          <button 
            onClick={openRecommendation}
            style={{ 
              background: 'white', 
              border: 'none', 
              borderRadius: '8px', 
              boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
              padding: '16px', 
              cursor: 'pointer',
              transition: 'all 0.2s ease',
              textAlign: 'left'
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.boxShadow = '0 8px 12px rgba(0, 0, 0, 0.15)';
              e.currentTarget.style.transform = 'translateY(-2px)';
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.boxShadow = '0 4px 6px rgba(0, 0, 0, 0.1)';
              e.currentTarget.style.transform = 'translateY(0)';
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              <div style={{ background: '#dcfce7', padding: '8px', borderRadius: '8px' }}>
                💡
              </div>
              <div>
                <h2 style={{ margin: '0 0 4px 0', fontSize: '18px', fontWeight: '600', color: '#1f2937' }}>Recommendation</h2>
                <p style={{ margin: 0, fontSize: '14px', color: '#6b7280' }}>AI-powered meeting suggestions</p>
              </div>
            </div>
          </button>

          {/* Analytics */}
          <button 
            onClick={openAnalytics}
            style={{ 
              background: 'white', 
              border: 'none', 
              borderRadius: '8px', 
              boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
              padding: '16px', 
              cursor: 'pointer',
              transition: 'all 0.2s ease',
              textAlign: 'left'
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.boxShadow = '0 8px 12px rgba(0, 0, 0, 0.15)';
              e.currentTarget.style.transform = 'translateY(-2px)';
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.boxShadow = '0 4px 6px rgba(0, 0, 0, 0.1)';
              e.currentTarget.style.transform = 'translateY(0)';
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              <div style={{ background: '#fef3c7', padding: '8px', borderRadius: '8px' }}>
                📊
              </div>
              <div>
                <h2 style={{ margin: '0 0 4px 0', fontSize: '18px', fontWeight: '600', color: '#1f2937' }}>Analytics</h2>
                <p style={{ margin: 0, fontSize: '14px', color: '#6b7280' }}>Meeting performance metrics</p>
              </div>
            </div>
          </button>

          {/* Sentiment */}
          <button 
            onClick={openSentiment}
            style={{ 
              background: 'white', 
              border: 'none', 
              borderRadius: '8px', 
              boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
              padding: '16px', 
              cursor: 'pointer',
              transition: 'all 0.2s ease',
              textAlign: 'left'
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.boxShadow = '0 8px 12px rgba(0, 0, 0, 0.15)';
              e.currentTarget.style.transform = 'translateY(-2px)';
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.boxShadow = '0 4px 6px rgba(0, 0, 0, 0.1)';
              e.currentTarget.style.transform = 'translateY(0)';
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              <div style={{ background: '#f3e8ff', padding: '8px', borderRadius: '8px' }}>
                😊
              </div>
              <div>
                <h2 style={{ margin: '0 0 4px 0', fontSize: '18px', fontWeight: '600', color: '#1f2937' }}>Sentiment</h2>
                <p style={{ margin: 0, fontSize: '14px', color: '#6b7280' }}>Emotional tone analysis</p>
              </div>
            </div>
          </button>
        </div>

        {/* Info */}
        <div style={{ 
          marginTop: '20px',
          padding: '16px',
          backgroundColor: 'rgba(255, 255, 255, 0.9)',
          borderRadius: '8px',
          textAlign: 'center'
        }}>
          <p style={{ margin: 0, fontSize: '14px', color: '#6b7280' }}>
            Click any tool above to open it in a new sidecar window
          </p>
        </div>

        {/* End Meeting Button */}
        <button 
          onClick={endMeeting}
          style={{ 
            width: '100%',
            marginTop: '20px',
            background: 'linear-gradient(135deg, #EF4444 0%, #DC2626 100%)', 
            border: 'none', 
            borderRadius: '8px', 
            padding: '16px',
            cursor: 'pointer',
            boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)',
            transition: 'all 0.2s',
            color: 'white',
            fontSize: '16px',
            fontWeight: '600'
          }}
          onMouseEnter={(e) => {
            e.currentTarget.style.transform = 'translateY(-2px)';
            e.currentTarget.style.boxShadow = '0 6px 8px rgba(0, 0, 0, 0.15)';
          }}
          onMouseLeave={(e) => {
            e.currentTarget.style.transform = 'translateY(0)';
            e.currentTarget.style.boxShadow = '0 4px 6px rgba(0, 0, 0, 0.1)';
          }}
        >
          🏁 End Meeting
        </button>
      </div>
    </div>
  );
};