// AnalyticsView.tsx - Meeting analytics with AI recommendations

import React, { useState, useEffect } from 'react';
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

interface Recommendation {
  id: string;
  type: 'insight' | 'action' | 'warning';
  title: string;
  description: string;
  priority: 'high' | 'medium' | 'low';
  timestamp: number;
}

export const AnalyticsView: React.FC = () => {
  const [, setSegments] = useState<TranscriptSegment[]>([]);
  const [recommendations, setRecommendations] = useState<Recommendation[]>([]);
  const [meetingStats, setMeetingStats] = useState({
    totalSpeakers: 0,
    totalDuration: 0,
    avgConfidence: 0,
    totalSegments: 0
  });

  useEffect(() => {
    // Listen for transcript segments
    const unlisten = listen<TranscriptSegment>('transcript-segment', (event) => {
      const segment = event.payload;
      setSegments(prev => {
        const updated = [...prev, segment];
        updateStats(updated);
        generateRecommendations(segment, updated);
        return updated;
      });
    });

    return () => {
      unlisten.then(fn => fn());
    };
  }, []);

  const updateStats = (allSegments: TranscriptSegment[]) => {
    if (allSegments.length === 0) return;

    const speakers = new Set(allSegments.map(s => s.speaker || 'Unknown'));
    const latestSegment = allSegments[allSegments.length - 1];
    const avgConf = allSegments.reduce((acc, s) => acc + s.confidence, 0) / allSegments.length;

    setMeetingStats({
      totalSpeakers: speakers.size,
      totalDuration: latestSegment.end_time,
      avgConfidence: avgConf,
      totalSegments: allSegments.length
    });
  };

  const generateRecommendations = (segment: TranscriptSegment, _allSegments: TranscriptSegment[]) => {
    const newRecommendations: Recommendation[] = [];

    // Generate recommendations based on patterns
    const lowerText = segment.text.toLowerCase();

    // Check for questions
    if (lowerText.includes('?') || lowerText.includes('question') || lowerText.includes('how') || lowerText.includes('what') || lowerText.includes('why')) {
      newRecommendations.push({
        id: `q-${Date.now()}`,
        type: 'action',
        title: 'Question Detected',
        description: `Ensure to answer: "${segment.text.substring(0, 50)}..."`,
        priority: 'high',
        timestamp: segment.start_time
      });
    }

    // Check for pricing mentions
    if (lowerText.includes('price') || lowerText.includes('cost') || lowerText.includes('budget') || lowerText.includes('pricing')) {
      newRecommendations.push({
        id: `p-${Date.now()}`,
        type: 'insight',
        title: 'Pricing Discussion',
        description: 'Consider sharing pricing infographic or success stories with ROI data',
        priority: 'high',
        timestamp: segment.start_time
      });
    }

    // Check for pain points
    if (lowerText.includes('problem') || lowerText.includes('issue') || lowerText.includes('challenge') || lowerText.includes('difficult')) {
      newRecommendations.push({
        id: `pain-${Date.now()}`,
        type: 'insight',
        title: 'Pain Point Identified',
        description: 'Customer mentioned a challenge - consider addressing with relevant case study',
        priority: 'medium',
        timestamp: segment.start_time
      });
    }

    // Check for competitor mentions
    if (lowerText.includes('competitor') || lowerText.includes('alternative') || lowerText.includes('versus') || lowerText.includes('compared to')) {
      newRecommendations.push({
        id: `comp-${Date.now()}`,
        type: 'action',
        title: 'Competitive Discussion',
        description: 'Highlight your unique differentiators and success stories',
        priority: 'high',
        timestamp: segment.start_time
      });
    }

    // Check meeting duration for engagement tips
    if (meetingStats.totalDuration > 1800 && meetingStats.totalDuration < 1900) { // Around 30 minutes
      newRecommendations.push({
        id: `time-${Date.now()}`,
        type: 'warning',
        title: 'Meeting Duration Alert',
        description: 'Meeting is approaching 30 minutes - consider wrapping up or scheduling follow-up',
        priority: 'medium',
        timestamp: segment.start_time
      });
    }

    // Check for low confidence
    if (segment.confidence < 0.5) {
      newRecommendations.push({
        id: `conf-${Date.now()}`,
        type: 'warning',
        title: 'Audio Quality Issue',
        description: 'Low transcription confidence detected - check audio quality or ask speaker to repeat',
        priority: 'low',
        timestamp: segment.start_time
      });
    }

    if (newRecommendations.length > 0) {
      setRecommendations(prev => [...prev, ...newRecommendations].slice(-10)); // Keep last 10
    }
  };

  const getRecommendationIcon = (type: string) => {
    switch (type) {
      case 'insight': return '💡';
      case 'action': return '🎯';
      case 'warning': return '⚠️';
      default: return '📌';
    }
  };

  const getRecommendationColor = (type: string) => {
    switch (type) {
      case 'insight': return { bg: '#EFF6FF', border: '#3B82F6', text: '#1E40AF' };
      case 'action': return { bg: '#F0FDF4', border: '#10B981', text: '#065F46' };
      case 'warning': return { bg: '#FEF3C7', border: '#F59E0B', text: '#92400E' };
      default: return { bg: '#F3F4F6', border: '#6B7280', text: '#1F2937' };
    }
  };

  const formatDuration = (seconds: number) => {
    const mins = Math.floor(seconds / 60);
    const secs = Math.floor(seconds % 60);
    return `${mins}:${secs.toString().padStart(2, '0')}`;
  };

  return (
    <div style={{ 
      minHeight: '100vh', 
      background: 'linear-gradient(135deg, #667eea 0%, #764ba2 100%)', 
      padding: '16px',
      fontFamily: 'system-ui, -apple-system, sans-serif'
    }}>
      <div style={{ maxWidth: '1000px', margin: '0 auto' }}>
        {/* Header */}
        <div style={{ 
          background: 'white', 
          borderRadius: '8px', 
          boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
          padding: '20px', 
          marginBottom: '20px' 
        }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
            <div style={{ fontSize: '32px' }}>📊</div>
            <div>
              <h1 style={{ margin: '0 0 4px 0', fontSize: '24px', fontWeight: 'bold', color: '#1f2937' }}>
                Meeting Analytics
              </h1>
              <p style={{ margin: 0, color: '#6b7280', fontSize: '14px' }}>
                Live performance metrics and AI-powered recommendations
              </p>
            </div>
          </div>
        </div>

        {/* Stats Grid */}
        <div style={{ 
          display: 'grid', 
          gridTemplateColumns: 'repeat(auto-fit, minmax(200px, 1fr))', 
          gap: '16px',
          marginBottom: '20px'
        }}>
          <div style={{ 
            background: 'white', 
            borderRadius: '8px', 
            boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
            padding: '20px' 
          }}>
            <div style={{ fontSize: '14px', color: '#6b7280', marginBottom: '8px' }}>Duration</div>
            <div style={{ fontSize: '28px', fontWeight: 'bold', color: '#3B82F6' }}>
              {formatDuration(meetingStats.totalDuration)}
            </div>
          </div>

          <div style={{ 
            background: 'white', 
            borderRadius: '8px', 
            boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
            padding: '20px' 
          }}>
            <div style={{ fontSize: '14px', color: '#6b7280', marginBottom: '8px' }}>Speakers</div>
            <div style={{ fontSize: '28px', fontWeight: 'bold', color: '#10B981' }}>
              {meetingStats.totalSpeakers}
            </div>
          </div>

          <div style={{ 
            background: 'white', 
            borderRadius: '8px', 
            boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
            padding: '20px' 
          }}>
            <div style={{ fontSize: '14px', color: '#6b7280', marginBottom: '8px' }}>Segments</div>
            <div style={{ fontSize: '28px', fontWeight: 'bold', color: '#8B5CF6' }}>
              {meetingStats.totalSegments}
            </div>
          </div>

          <div style={{ 
            background: 'white', 
            borderRadius: '8px', 
            boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
            padding: '20px' 
          }}>
            <div style={{ fontSize: '14px', color: '#6b7280', marginBottom: '8px' }}>Avg Confidence</div>
            <div style={{ fontSize: '28px', fontWeight: 'bold', color: '#F59E0B' }}>
              {(meetingStats.avgConfidence * 100).toFixed(0)}%
            </div>
          </div>
        </div>

        {/* AI Recommendations */}
        <div style={{ 
          background: 'white', 
          borderRadius: '8px', 
          boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
          padding: '20px' 
        }}>
          <h2 style={{ margin: '0 0 16px 0', fontSize: '20px', fontWeight: '600', color: '#1f2937' }}>
            🤖 AI Recommendations
          </h2>

          {recommendations.length === 0 ? (
            <div style={{ 
              textAlign: 'center', 
              padding: '40px', 
              color: '#6b7280' 
            }}>
              <div style={{ fontSize: '48px', marginBottom: '16px' }}>🎯</div>
              <p>No recommendations yet</p>
              <p style={{ fontSize: '14px', marginTop: '8px' }}>
                AI will provide real-time insights as the conversation progresses
              </p>
            </div>
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
              {recommendations.slice().reverse().map((rec) => {
                const colors = getRecommendationColor(rec.type);
                return (
                  <div 
                    key={rec.id}
                    style={{ 
                      padding: '16px',
                      borderRadius: '8px',
                      backgroundColor: colors.bg,
                      borderLeft: `4px solid ${colors.border}`,
                      boxShadow: '0 1px 3px rgba(0, 0, 0, 0.1)'
                    }}
                  >
                    <div style={{ display: 'flex', alignItems: 'flex-start', gap: '12px' }}>
                      <div style={{ fontSize: '24px' }}>{getRecommendationIcon(rec.type)}</div>
                      <div style={{ flex: 1 }}>
                        <div style={{ 
                          display: 'flex', 
                          justifyContent: 'space-between', 
                          alignItems: 'center',
                          marginBottom: '4px'
                        }}>
                          <h3 style={{ 
                            margin: 0, 
                            fontSize: '16px', 
                            fontWeight: '600', 
                            color: colors.text 
                          }}>
                            {rec.title}
                          </h3>
                          <span style={{ 
                            fontSize: '11px', 
                            color: '#6b7280',
                            backgroundColor: 'rgba(255, 255, 255, 0.7)',
                            padding: '2px 8px',
                            borderRadius: '12px'
                          }}>
                            {formatDuration(rec.timestamp)}
                          </span>
                        </div>
                        <p style={{ margin: '4px 0 0 0', fontSize: '14px', color: colors.text, lineHeight: '1.5' }}>
                          {rec.description}
                        </p>
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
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
            Analytics and recommendations update in real-time based on conversation patterns
          </p>
        </div>
      </div>
    </div>
  );
};
