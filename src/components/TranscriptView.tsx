// TranscriptView.tsx - Real-time transcript display with recording controls

import React, { useState, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

interface TranscriptSegment {
  id: number | string; // Allow both number and string (start_time based)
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
  const [audioDevices, setAudioDevices] = useState<string>('');
  const [showDevices, setShowDevices] = useState(false);
  const [currentSegment, setCurrentSegment] = useState<TranscriptSegment | null>(null);
  const [partialText, setPartialText] = useState<string>('');
  const transcriptEndRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    // Setup event listeners for real-time transcript updates
    const setupEventListeners = async () => {
      try {
        // Listen for individual transcript segments
        const unlistenTranscriptSegment = await listen('transcript-segment', (event) => {
          console.log('New transcript segment:', event.payload);
          const segment = event.payload as TranscriptSegment;
          
          // Update transcript with proper timestamp-based organization
          setTranscript(prev => {
            const newTranscript = [...prev];
            
            // Find existing segment with same start_time (use start_time as primary key)
            const existingIndex = newTranscript.findIndex(s => 
              Math.abs(s.start_time - segment.start_time) < 0.1 // Allow small timing differences
            );
            
            if (existingIndex >= 0) {
              // Update existing segment (live streaming updates)
              console.log(`Updating existing segment at ${segment.start_time}s:`, segment.text);
              newTranscript[existingIndex] = segment;
            } else {
              // Add new segment in chronological order
              console.log(`Adding new segment at ${segment.start_time}s:`, segment.text);
              newTranscript.push(segment);
              // Sort by start_time to maintain chronological order
              newTranscript.sort((a, b) => a.start_time - b.start_time);
            }
            
            return newTranscript;
          });
          
          // Set as current segment for live updates
          setCurrentSegment(segment);
        });

        // Listen for low-latency partial captions
        const unlistenPartial = await listen<string>('transcript-partial', (event) => {
          const text = event.payload as string;
          // Replace partial text; will be cleared when a final segment arrives that appends content.
          setPartialText(text);
        });

        // Listen for recording state changes
        const unlistenRecordingStarted = await listen('recording-started', () => {
          console.log('Recording started');
          setIsRecording(true);
          setError(null);
          setCurrentSegment(null);
          setPartialText('');
        });

        const unlistenRecordingStopped = await listen('recording-stopped', () => {
          console.log('Recording stopped');
          setIsRecording(false);
          setCurrentSegment(null);
          // Keep last partial as context or clear; choose clear for now
          setPartialText('');
        });

        return () => {
          unlistenTranscriptSegment();
          unlistenPartial();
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

  const testAudioDevices = async () => {
    try {
      setError(null);
      const devices = await invoke('list_audio_devices') as string;
      setAudioDevices(devices);
      setShowDevices(true);
      console.log('Audio devices:', devices);
    } catch (error) {
      console.error('Failed to list audio devices:', error);
      setError('Failed to list audio devices: ' + (error as string));
    }
  };

  const getSpeakerColor = (speaker: string) => {
    return speaker === 'User' ? '#3b82f6' : '#10b981'; // Blue for User (mic), green for System
  };

  return (
    <>
      {/* CSS animations for live indicators */}
      <style>{`
        @keyframes pulse {
          0%, 100% { opacity: 1; }
          50% { opacity: 0.3; }
        }
        @keyframes blink {
          0%, 50% { opacity: 1; }
          51%, 100% { opacity: 0; }
        }
      `}</style>
      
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

            <button
              onClick={testAudioDevices}
              style={{
                padding: '8px 16px',
                backgroundColor: '#8b5cf6',
                color: 'white',
                border: 'none',
                borderRadius: '6px',
                fontWeight: '600',
                cursor: 'pointer'
              }}
            >
              🎤 Test Audio Devices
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

          {/* Audio Devices Display */}
          {showDevices && audioDevices && (
            <div style={{
              marginTop: '12px',
              padding: '12px',
              backgroundColor: '#f0f9ff',
              border: '1px solid #bae6fd',
              borderRadius: '6px',
              color: '#0c4a6e'
            }}>
              <div style={{ 
                display: 'flex', 
                justifyContent: 'space-between', 
                alignItems: 'center',
                marginBottom: '8px'
              }}>
                <h4 style={{ margin: 0, fontSize: '14px', fontWeight: '600' }}>
                  Available Audio Devices
                </h4>
                <button
                  onClick={() => setShowDevices(false)}
                  style={{
                    background: 'none',
                    border: 'none',
                    cursor: 'pointer',
                    fontSize: '16px'
                  }}
                >
                  ✕
                </button>
              </div>
              <pre style={{ 
                margin: 0, 
                fontSize: '12px', 
                fontFamily: 'monospace',
                whiteSpace: 'pre-wrap',
                maxHeight: '200px',
                overflow: 'auto'
              }}>
                {audioDevices}
              </pre>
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
                    {partialText && (
                      <p style={{ marginTop: '16px', color: '#374151' }}>
                        <span style={{ fontWeight: 600 }}>Live:</span> {partialText}
                        <span style={{
                          display: 'inline-block',
                          width: '4px',
                          height: '16px',
                          backgroundColor: '#3b82f6',
                          marginLeft: '4px',
                          animation: 'blink 1s infinite'
                        }} />
                      </p>
                    )}
                  </div>
                ) : (
                  <div>
                    <p style={{ fontSize: '18px', marginBottom: '8px' }}>No transcript available</p>
                    <p>Click "Start Recording" to begin transcription</p>
                  </div>
                )}
              </div>
            ) : (
              transcript.map((segment) => {
                // Use start_time as the primary comparison for current segment
                const isCurrentSegment = currentSegment && 
                  Math.abs(currentSegment.start_time - segment.start_time) < 0.1;
                const isLiveUpdating = isRecording && isCurrentSegment;
                
                return (
                  <div
                    key={`segment-${segment.start_time.toFixed(2)}`} // Use start_time as unique key
                    style={{
                      marginBottom: '16px',
                      padding: '12px',
                      backgroundColor: isLiveUpdating ? '#eff6ff' : '#f8fafc',
                      borderRadius: '8px',
                      borderLeft: `4px solid ${getSpeakerColor(segment.speaker)}`,
                      position: 'relative',
                      transition: 'background-color 0.3s ease'
                    }}
                  >
                    {isLiveUpdating && (
                      <div style={{
                        position: 'absolute',
                        top: '8px',
                        right: '8px',
                        display: 'flex',
                        alignItems: 'center',
                        fontSize: '12px',
                        color: '#3b82f6'
                      }}>
                        <div style={{
                          width: '8px',
                          height: '8px',
                          backgroundColor: '#3b82f6',
                          borderRadius: '50%',
                          marginRight: '6px',
                          animation: 'pulse 1.5s infinite'
                        }} />
                        Live
                      </div>
                    )}
                    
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
                        {segment.start_time.toFixed(2)}s - {segment.end_time.toFixed(2)}s
                      </span>
                    </div>
                    <p style={{ 
                      margin: 0, 
                      color: '#374151',
                      lineHeight: '1.5'
                    }}>
                      {segment.text}
                      {isLiveUpdating && (
                        <span style={{
                          display: 'inline-block',
                          width: '2px',
                          height: '16px',
                          backgroundColor: '#3b82f6',
                          marginLeft: '2px',
                          animation: 'blink 1s infinite'
                        }} />
                      )}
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
                );
              })
            )}
            {/* Live partial caption appended at bottom when there are existing segments */}
            {isRecording && partialText && (
              <div
                style={{
                  marginTop: '8px',
                  padding: '12px',
                  backgroundColor: '#ffffff',
                  borderRadius: '8px',
                  border: '1px solid #e0e7ff',
                  position: 'relative'
                }}
              >
                <div style={{
                  position: 'absolute',
                  top: '8px',
                  right: '8px',
                  display: 'flex',
                  alignItems: 'center',
                  fontSize: '12px',
                  color: '#3b82f6'
                }}>
                  <div style={{
                    width: '8px',
                    height: '8px',
                    backgroundColor: '#3b82f6',
                    borderRadius: '50%',
                    marginRight: '6px',
                    animation: 'pulse 1.5s infinite'
                  }} />
                  Live
                </div>
                <div style={{
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  marginBottom: '8px'
                }}>
                  <span style={{
                    fontWeight: 600,
                    color: '#3b82f6',
                    fontSize: '14px'
                  }}>
                    Live Caption
                  </span>
                  <span style={{ fontSize: '12px', color: '#6b7280' }}>…</span>
                </div>
                <p style={{ margin: 0, color: '#374151', lineHeight: '1.5' }}>
                  {partialText}
                  <span style={{
                    display: 'inline-block',
                    width: '2px',
                    height: '16px',
                    backgroundColor: '#3b82f6',
                    marginLeft: '2px',
                    animation: 'blink 1s infinite'
                  }} />
                </p>
              </div>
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
            <span>User (Microphone)</span>
          </div>
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <div style={{ 
              width: '16px', 
              height: '4px', 
              backgroundColor: '#10b981',
              borderRadius: '2px'
            }} />
            <span>System (Computer Audio)</span>
          </div>
        </div>
      </div>
      </div>
    </>
  );
};