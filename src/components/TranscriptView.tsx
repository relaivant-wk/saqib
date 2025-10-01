// TranscriptView.tsx - Real-time transcript display with recording controls

import React, { useState, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

interface TranscriptSegment {
  id: number;
  speaker: string;
  text: string;
  timestamp: string;
  confidence: number;
  start_time: number;
  end_time: number;
}

export const TranscriptView: React.FC = () => {
  const [isRecording, setIsRecording] = useState(false);
  const [transcript, setTranscript] = useState<TranscriptSegment[]>([]);
  const [error, setError] = useState<string | null>(null);
  const transcriptEndRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    // Setup event listeners for real-time transcript updates
    const setupEventListeners = async () => {
      try {
        // Listen for transcript updates
        const unlistenTranscript = await listen('transcript-updated', (event) => {
          console.log('Transcript updated:', event.payload);
          setTranscript(event.payload as TranscriptSegment[]);
        });

        // Listen for recording state changes
        const unlistenRecordingStarted = await listen('recording-started', () => {
          console.log('Recording started');
          setIsRecording(true);
          setError(null);
        });

        const unlistenRecordingStopped = await listen('recording-stopped', () => {
          console.log('Recording stopped');
          setIsRecording(false);
        });

        return () => {
          unlistenTranscript();
          unlistenRecordingStarted();
          unlistenRecordingStopped();
        };
      } catch (error) {
        console.error('Failed to setup event listeners:', error);
        setError('Failed to setup real-time updates');
        return () => {};
      }
    };

    const eventCleanup = setupEventListeners();

    // Load existing transcript on mount
    loadTranscript();

    return () => {
      eventCleanup.then(cleanup => cleanup());
    };
  }, []);

  // Auto-scroll to bottom when new transcript segments arrive
  useEffect(() => {
    if (transcriptEndRef.current) {
      transcriptEndRef.current.scrollIntoView({ behavior: 'smooth' });
    }
  }, [transcript]);

  const loadTranscript = async () => {
    try {
      const segments = await invoke('get_transcript') as TranscriptSegment[];
      setTranscript(segments);
    } catch (error) {
      console.error('Failed to load transcript:', error);
      setError('Failed to load transcript');
    }
  };

  const startRecording = async () => {
    try {
      setError(null);
      const result = await invoke('start_audio_recording');
      console.log('Recording started:', result);
    } catch (error) {
      console.error('Failed to start recording:', error);
      setError('Failed to start recording: ' + (error as string));
    }
  };

  const stopRecording = async () => {
    try {
      const result = await invoke('stop_audio_recording');
      console.log('Recording stopped:', result);
    } catch (error) {
      console.error('Failed to stop recording:', error);
      setError('Failed to stop recording: ' + (error as string));
    }
  };

  const clearTranscript = async () => {
    try {
      await invoke('clear_transcript');
      setTranscript([]);
    } catch (error) {
      console.error('Failed to clear transcript:', error);
      setError('Failed to clear transcript');
    }
  };

  const formatTimestamp = (timestamp: string) => {
    const date = new Date(parseInt(timestamp) * 1000);
    return date.toLocaleTimeString();
  };

  const getSpeakerColor = (speaker: string) => {
    return speaker === 'Speaker A' ? '#3b82f6' : '#10b981'; // Blue for mic, green for system
  };

  return (
    <div style={{ 
      minHeight: '100vh', 
      background: 'linear-gradient(135deg, #667eea 0%, #764ba2 100%)', 
      padding: '16px',
      fontFamily: 'system-ui, -apple-system, sans-serif'
    }}>
      <div style={{ maxWidth: '800px', margin: '0 auto' }}>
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
              <h1 style={{ margin: '0 0 8px 0', fontSize: '24px', fontWeight: 'bold', color: '#1f2937' }}>
                Live Transcript
              </h1>
              <p style={{ margin: 0, color: '#6b7280' }}>
                Real-time transcription of meeting audio
              </p>
            </div>
            
            {/* Recording Status */}
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              {isRecording && (
                <div style={{ 
                  width: '12px', 
                  height: '12px', 
                  backgroundColor: '#ef4444', 
                  borderRadius: '50%',
                  animation: 'pulse 2s infinite'
                }} />
              )}
              <span style={{ 
                fontSize: '14px', 
                fontWeight: '600',
                color: isRecording ? '#ef4444' : '#6b7280'
              }}>
                {isRecording ? 'Recording' : 'Not Recording'}
              </span>
            </div>
          </div>

          {/* Controls */}
          <div style={{ 
            marginTop: '16px', 
            display: 'flex', 
            gap: '12px',
            flexWrap: 'wrap'
          }}>
            {!isRecording ? (
              <button
                onClick={startRecording}
                style={{
                  padding: '8px 16px',
                  backgroundColor: '#ef4444',
                  color: 'white',
                  border: 'none',
                  borderRadius: '6px',
                  fontWeight: '600',
                  cursor: 'pointer',
                  display: 'flex',
                  alignItems: 'center',
                  gap: '8px'
                }}
              >
                🔴 Start Recording
              </button>
            ) : (
              <button
                onClick={stopRecording}
                style={{
                  padding: '8px 16px',
                  backgroundColor: '#6b7280',
                  color: 'white',
                  border: 'none',
                  borderRadius: '6px',
                  fontWeight: '600',
                  cursor: 'pointer'
                }}
              >
                ⏹️ Stop Recording
              </button>
            )}
            
            <button
              onClick={clearTranscript}
              style={{
                padding: '8px 16px',
                backgroundColor: '#f59e0b',
                color: 'white',
                border: 'none',
                borderRadius: '6px',
                fontWeight: '600',
                cursor: 'pointer'
              }}
            >
              🗑️ Clear
            </button>
            
            <button
              onClick={loadTranscript}
              style={{
                padding: '8px 16px',
                backgroundColor: '#3b82f6',
                color: 'white',
                border: 'none',
                borderRadius: '6px',
                fontWeight: '600',
                cursor: 'pointer'
              }}
            >
              🔄 Refresh
            </button>
          </div>

          {/* Error Display */}
          {error && (
            <div style={{
              marginTop: '12px',
              padding: '12px',
              backgroundColor: '#fef2f2',
              border: '1px solid #fecaca',
              borderRadius: '6px',
              color: '#dc2626'
            }}>
              {error}
            </div>
          )}
        </div>

        {/* Transcript Display */}
        <div style={{ 
          background: 'white', 
          borderRadius: '8px', 
          boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
          height: '500px',
          display: 'flex',
          flexDirection: 'column'
        }}>
          <div style={{
            padding: '16px',
            borderBottom: '1px solid #e5e7eb',
            backgroundColor: '#f9fafb',
            borderRadius: '8px 8px 0 0'
          }}>
            <h3 style={{ margin: 0, fontSize: '16px', fontWeight: '600', color: '#374151' }}>
              Conversation ({transcript.length} segments)
            </h3>
          </div>
          
          <div style={{
            flex: 1,
            overflow: 'auto',
            padding: '16px'
          }}>
            {transcript.length === 0 ? (
              <div style={{ 
                textAlign: 'center', 
                color: '#9ca3af', 
                marginTop: '40px' 
              }}>
                {isRecording ? (
                  <div>
                    <p style={{ fontSize: '18px', marginBottom: '8px' }}>🎤 Listening...</p>
                    <p>Start speaking to see live transcription</p>
                  </div>
                ) : (
                  <div>
                    <p style={{ fontSize: '18px', marginBottom: '8px' }}>No transcript available</p>
                    <p>Click "Start Recording" to begin transcription</p>
                  </div>
                )}
              </div>
            ) : (
              transcript.map((segment) => (
                <div
                  key={segment.id}
                  style={{
                    marginBottom: '16px',
                    padding: '12px',
                    backgroundColor: '#f8fafc',
                    borderRadius: '8px',
                    borderLeft: `4px solid ${getSpeakerColor(segment.speaker)}`
                  }}
                >
                  <div style={{ 
                    display: 'flex', 
                    justifyContent: 'space-between', 
                    alignItems: 'center',
                    marginBottom: '8px'
                  }}>
                    <span style={{ 
                      fontWeight: '600', 
                      color: getSpeakerColor(segment.speaker),
                      fontSize: '14px'
                    }}>
                      {segment.speaker}
                    </span>
                    <span style={{ 
                      fontSize: '12px', 
                      color: '#6b7280' 
                    }}>
                      {formatTimestamp(segment.timestamp)}
                    </span>
                  </div>
                  <p style={{ 
                    margin: 0, 
                    color: '#374151',
                    lineHeight: '1.5'
                  }}>
                    {segment.text}
                  </p>
                  {segment.confidence < 0.8 && (
                    <div style={{ 
                      fontSize: '12px', 
                      color: '#f59e0b',
                      marginTop: '4px'
                    }}>
                      ⚠️ Low confidence ({Math.round(segment.confidence * 100)}%)
                    </div>
                  )}
                </div>
              ))
            )}
            <div ref={transcriptEndRef} />
          </div>
        </div>

        {/* Legend */}
        <div style={{ 
          marginTop: '16px',
          padding: '12px',
          backgroundColor: 'rgba(255, 255, 255, 0.9)',
          borderRadius: '6px',
          display: 'flex',
          gap: '20px',
          fontSize: '14px'
        }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <div style={{ 
              width: '16px', 
              height: '4px', 
              backgroundColor: '#3b82f6',
              borderRadius: '2px'
            }} />
            <span>Speaker A (Microphone)</span>
          </div>
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <div style={{ 
              width: '16px', 
              height: '4px', 
              backgroundColor: '#10b981',
              borderRadius: '2px'
            }} />
            <span>Speaker B (System Audio)</span>
          </div>
        </div>
      </div>

      <style>{`
        @keyframes pulse {
          0%, 100% { opacity: 1; }
          50% { opacity: 0.3; }
        }
      `}</style>
    </div>
  );
};