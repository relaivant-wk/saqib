// PostMeetingSummaryView.tsx - Post-meeting summary with transcript, sentiment, and notes

import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import ReactECharts from 'echarts-for-react';

interface MeetingSummary {
  speakerB: {
    name: string;
    totalSegments: number;
    totalDuration: number;
    avgSentiment: number;
    topKeywords: string[];
    transcriptSummary: string;
    fullTranscript: Array<{ timestamp: string; text: string }>;
  };
  overallSentiment: {
    positive: number;
    negative: number;
    neutral: number;
    compound: number;
  };
  sentimentTimeline: Array<{
    timestamp: number;
    positive: number;
    negative: number;
    neutral: number;
    compound: number;
  }>;
  aiNotes: Array<{
    category: string;
    icon: string;
    content: string;
  }>;
  keyMoments: Array<{
    time: string;
    description: string;
    type: 'positive' | 'neutral' | 'action';
  }>;
}

export const PostMeetingSummaryView: React.FC = () => {
  const [isExpanded, setIsExpanded] = useState(false);

  // Mock data for demo - replace with actual data from meeting
  const mockSummary: MeetingSummary = {
    speakerB: {
      name: "Customer (Speaker B)",
      totalSegments: 47,
      totalDuration: 892, // seconds
      avgSentiment: 0.65,
      topKeywords: ["pricing", "features", "integration", "timeline", "budget"],
      transcriptSummary: "The customer expressed strong interest in the product, particularly focusing on pricing flexibility and integration capabilities. They mentioned current challenges with their existing solution and showed enthusiasm about the automation features. Several questions were raised about implementation timeline and ROI metrics.",
      fullTranscript: [
        { timestamp: "0:15", text: "Thanks for taking the time to meet with me today. I've been researching solutions for our team." },
        { timestamp: "2:34", text: "That's interesting. How does the pricing work for teams of our size?" },
        { timestamp: "5:12", text: "We're currently using a competitor, but we're not happy with their integration options." },
        { timestamp: "7:45", text: "The automation features you mentioned sound really promising. Can you show me more?" },
        { timestamp: "10:23", text: "What kind of timeline are we looking at for implementation?" },
        { timestamp: "12:56", text: "I really like what I'm seeing. What are the next steps?" },
        { timestamp: "14:30", text: "Perfect. I'll discuss this with our team and get back to you by end of week." }
      ]
    },
    overallSentiment: {
      positive: 0.72,
      negative: 0.08,
      neutral: 0.20,
      compound: 0.65
    },
    sentimentTimeline: [
      { timestamp: 0, positive: 0.5, negative: 0.1, neutral: 0.4, compound: 0.4 },
      { timestamp: 180000, positive: 0.6, negative: 0.15, neutral: 0.25, compound: 0.45 },
      { timestamp: 360000, positive: 0.7, negative: 0.1, neutral: 0.2, compound: 0.6 },
      { timestamp: 540000, positive: 0.75, negative: 0.05, neutral: 0.2, compound: 0.7 },
      { timestamp: 720000, positive: 0.8, negative: 0.05, neutral: 0.15, compound: 0.75 },
      { timestamp: 892000, positive: 0.85, negative: 0.03, neutral: 0.12, compound: 0.82 }
    ],
    aiNotes: [
      {
        category: "Key Interests",
        icon: "🎯",
        content: "Customer highly interested in automation features and integration capabilities. Pricing flexibility is a key concern."
      },
      {
        category: "Pain Points",
        icon: "⚠️",
        content: "Currently unhappy with competitor's integration options. Looking for better workflow automation."
      },
      {
        category: "Buying Signals",
        icon: "✅",
        content: "Asked about implementation timeline and next steps. Plans to discuss with team by end of week - strong buying intent."
      },
      {
        category: "Recommended Actions",
        icon: "📋",
        content: "Follow up with pricing proposal, integration documentation, and case study showing ROI. Schedule demo with technical team."
      }
    ],
    keyMoments: [
      { time: "2:34", description: "Pricing inquiry - showed budget concern", type: "neutral" },
      { time: "5:12", description: "Mentioned competitor dissatisfaction", type: "positive" },
      { time: "7:45", description: "Expressed excitement about automation", type: "positive" },
      { time: "12:56", description: "Asked about next steps - buying signal", type: "action" },
      { time: "14:30", description: "Committed to team discussion and timeline", type: "action" }
    ]
  };

  const toggleExpand = async () => {
    try {
      if (!isExpanded) {
        // Expand window to larger size
        await invoke('resize_compact_window', { width: 900, height: 800 });
      } else {
        // Collapse back to compact size
        await invoke('resize_compact_window', { width: 450, height: 600 });
      }
      setIsExpanded(!isExpanded);
    } catch (error) {
      console.error('Failed to resize window:', error);
    }
  };

  const getSentimentColor = (compound: number) => {
    if (compound >= 0.5) return '#10B981';
    if (compound >= 0) return '#F59E0B';
    return '#EF4444';
  };

  const getSentimentLabel = (compound: number) => {
    if (compound >= 0.5) return 'Very Positive';
    if (compound >= 0.2) return 'Positive';
    if (compound >= -0.2) return 'Neutral';
    if (compound >= -0.5) return 'Negative';
    return 'Very Negative';
  };

  const formatDuration = (seconds: number) => {
    const mins = Math.floor(seconds / 60);
    const secs = seconds % 60;
    return `${mins}:${secs.toString().padStart(2, '0')}`;
  };

  const getChartOption = () => {
    return {
      title: {
        text: 'Sentiment Progression',
        left: 'center',
        textStyle: { fontSize: 14, fontWeight: 600 }
      },
      tooltip: {
        trigger: 'axis',
        formatter: (params: any) => {
          if (!params || params.length === 0) return '';
          const timeInSeconds = Math.round(params[0].data[0] / 1000);
          const mins = Math.floor(timeInSeconds / 60);
          const secs = timeInSeconds % 60;
          let result = `Time: ${mins}:${secs.toString().padStart(2, '0')}<br/>`;
          params.forEach((param: any) => {
            result += `${param.seriesName}: ${param.data[1].toFixed(2)}<br/>`;
          });
          return result;
        }
      },
      legend: {
        data: ['Positive', 'Negative', 'Compound'],
        bottom: 5,
        textStyle: { fontSize: 11 }
      },
      grid: {
        left: '10%',
        right: '5%',
        bottom: '15%',
        top: '15%',
        containLabel: true
      },
      xAxis: {
        type: 'value',
        name: 'Time',
        nameTextStyle: { fontSize: 11 },
        axisLabel: {
          fontSize: 10,
          formatter: (value: number) => {
            const s = Math.round(value / 1000);
            const m = Math.floor(s / 60);
            return `${m}:${(s % 60).toString().padStart(2, '0')}`;
          }
        }
      },
      yAxis: {
        type: 'value',
        name: 'Score',
        nameTextStyle: { fontSize: 11 },
        axisLabel: { fontSize: 10 },
        min: -1,
        max: 1
      },
      series: [
        {
          name: 'Positive',
          type: 'line',
          data: mockSummary.sentimentTimeline.map(d => [d.timestamp, d.positive]),
          itemStyle: { color: '#10B981' },
          lineStyle: { width: 2 },
          smooth: true
        },
        {
          name: 'Negative',
          type: 'line',
          data: mockSummary.sentimentTimeline.map(d => [d.timestamp, d.negative]),
          itemStyle: { color: '#EF4444' },
          lineStyle: { width: 2 },
          smooth: true
        },
        {
          name: 'Compound',
          type: 'line',
          data: mockSummary.sentimentTimeline.map(d => [d.timestamp, d.compound]),
          itemStyle: { color: '#3B82F6' },
          lineStyle: { width: 3 },
          smooth: true
        }
      ]
    };
  };

  const getMomentColor = (type: string) => {
    switch (type) {
      case 'positive': return { bg: '#ECFDF5', border: '#10B981', text: '#065F46' };
      case 'action': return { bg: '#EFF6FF', border: '#3B82F6', text: '#1E40AF' };
      default: return { bg: '#FEF3C7', border: '#F59E0B', text: '#92400E' };
    }
  };

  return (
    <div style={{ 
      minHeight: '100vh', 
      background: 'linear-gradient(135deg, #667eea 0%, #764ba2 100%)', 
      padding: '16px',
      fontFamily: 'system-ui, -apple-system, sans-serif',
      overflow: 'auto'
    }}>
      <div style={{ maxWidth: isExpanded ? '100%' : '420px', margin: '0 auto' }}>
        {/* Header */}
        <div style={{ 
          background: 'white', 
          borderRadius: '8px', 
          boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
          padding: '16px', 
          marginBottom: '16px' 
        }}>
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              <div style={{ fontSize: '28px' }}>📊</div>
              <div>
                <h1 style={{ margin: '0 0 4px 0', fontSize: '20px', fontWeight: 'bold', color: '#1f2937' }}>
                  Meeting Summary
                </h1>
                <p style={{ margin: 0, color: '#6b7280', fontSize: '13px' }}>
                  Duration: {formatDuration(mockSummary.speakerB.totalDuration)}
                </p>
              </div>
            </div>
            <button
              onClick={toggleExpand}
              style={{
                padding: '8px 16px',
                background: isExpanded ? '#EF4444' : '#667eea',
                color: 'white',
                border: 'none',
                borderRadius: '6px',
                cursor: 'pointer',
                fontSize: '13px',
                fontWeight: '600',
                transition: 'all 0.2s'
              }}
              onMouseEnter={(e) => e.currentTarget.style.opacity = '0.9'}
              onMouseLeave={(e) => e.currentTarget.style.opacity = '1'}
            >
              {isExpanded ? '🔽 Collapse' : '🔼 Expand'}
            </button>
          </div>
        </div>

        {/* Overall Sentiment Card */}
        <div style={{ 
          background: 'white', 
          borderRadius: '8px', 
          boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
          padding: '16px', 
          marginBottom: '16px' 
        }}>
          <h2 style={{ margin: '0 0 12px 0', fontSize: '16px', fontWeight: '600', color: '#1f2937' }}>
            😊 Overall Sentiment
          </h2>
          <div style={{ 
            display: 'flex', 
            alignItems: 'center', 
            gap: '12px',
            marginBottom: '12px'
          }}>
            <div style={{
              flex: 1,
              textAlign: 'center',
              padding: '12px',
              borderRadius: '8px',
              background: `${getSentimentColor(mockSummary.overallSentiment.compound)}20`,
              border: `2px solid ${getSentimentColor(mockSummary.overallSentiment.compound)}`
            }}>
              <div style={{ 
                fontSize: '32px', 
                fontWeight: 'bold', 
                color: getSentimentColor(mockSummary.overallSentiment.compound) 
              }}>
                {mockSummary.overallSentiment.compound.toFixed(2)}
              </div>
              <div style={{ fontSize: '12px', color: '#6b7280', marginTop: '4px' }}>
                {getSentimentLabel(mockSummary.overallSentiment.compound)}
              </div>
            </div>
          </div>
          <div style={{ 
            display: 'grid', 
            gridTemplateColumns: '1fr 1fr 1fr', 
            gap: '8px' 
          }}>
            <div style={{ textAlign: 'center', padding: '8px', background: '#F0FDF4', borderRadius: '6px' }}>
              <div style={{ fontSize: '11px', color: '#6b7280' }}>Positive</div>
              <div style={{ fontSize: '16px', fontWeight: '600', color: '#10B981' }}>
                {(mockSummary.overallSentiment.positive * 100).toFixed(0)}%
              </div>
            </div>
            <div style={{ textAlign: 'center', padding: '8px', background: '#FEF2F2', borderRadius: '6px' }}>
              <div style={{ fontSize: '11px', color: '#6b7280' }}>Negative</div>
              <div style={{ fontSize: '16px', fontWeight: '600', color: '#EF4444' }}>
                {(mockSummary.overallSentiment.negative * 100).toFixed(0)}%
              </div>
            </div>
            <div style={{ textAlign: 'center', padding: '8px', background: '#F3F4F6', borderRadius: '6px' }}>
              <div style={{ fontSize: '11px', color: '#6b7280' }}>Neutral</div>
              <div style={{ fontSize: '16px', fontWeight: '600', color: '#6B7280' }}>
                {(mockSummary.overallSentiment.neutral * 100).toFixed(0)}%
              </div>
            </div>
          </div>
        </div>

        {/* Transcript Summary */}
        <div style={{ 
          background: 'white', 
          borderRadius: '8px', 
          boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
          padding: '16px', 
          marginBottom: '16px' 
        }}>
          <h2 style={{ margin: '0 0 12px 0', fontSize: '16px', fontWeight: '600', color: '#1f2937' }}>
            📝 {mockSummary.speakerB.name}
          </h2>
          <p style={{ margin: '0 0 12px 0', fontSize: '14px', color: '#4b5563', lineHeight: '1.6' }}>
            {mockSummary.speakerB.transcriptSummary}
          </p>
          <div style={{ 
            display: 'flex', 
            gap: '8px', 
            flexWrap: 'wrap',
            marginBottom: '12px'
          }}>
            {mockSummary.speakerB.topKeywords.map(keyword => (
              <span 
                key={keyword}
                style={{
                  padding: '4px 12px',
                  background: '#EFF6FF',
                  color: '#1E40AF',
                  borderRadius: '12px',
                  fontSize: '12px',
                  fontWeight: '500'
                }}
              >
                {keyword}
              </span>
            ))}
          </div>
          <div style={{ 
            display: 'grid', 
            gridTemplateColumns: isExpanded ? '1fr 1fr 1fr' : '1fr 1fr', 
            gap: '8px',
            fontSize: '12px',
            color: '#6b7280'
          }}>
            <div>📊 {mockSummary.speakerB.totalSegments} segments</div>
            <div>⏱️ {formatDuration(mockSummary.speakerB.totalDuration)}</div>
            {isExpanded && <div>😊 Avg: {mockSummary.speakerB.avgSentiment.toFixed(2)}</div>}
          </div>
        </div>

        {/* AI Notes */}
        <div style={{ 
          background: 'white', 
          borderRadius: '8px', 
          boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
          padding: '16px', 
          marginBottom: '16px' 
        }}>
          <h2 style={{ margin: '0 0 12px 0', fontSize: '16px', fontWeight: '600', color: '#1f2937' }}>
            🤖 AI Analysis & Notes
          </h2>
          <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
            {mockSummary.aiNotes.map((note, index) => (
              <div 
                key={index}
                style={{
                  padding: '12px',
                  background: '#F9FAFB',
                  borderRadius: '6px',
                  borderLeft: '3px solid #667eea'
                }}
              >
                <div style={{ 
                  display: 'flex', 
                  alignItems: 'center', 
                  gap: '8px',
                  marginBottom: '4px'
                }}>
                  <span style={{ fontSize: '16px' }}>{note.icon}</span>
                  <span style={{ fontSize: '13px', fontWeight: '600', color: '#1f2937' }}>
                    {note.category}
                  </span>
                </div>
                <p style={{ margin: 0, fontSize: '13px', color: '#4b5563', lineHeight: '1.5' }}>
                  {note.content}
                </p>
              </div>
            ))}
          </div>
        </div>

        {isExpanded && (
          <>
            {/* Sentiment Timeline Chart */}
            <div style={{ 
              background: 'white', 
              borderRadius: '8px', 
              boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
              padding: '16px', 
              marginBottom: '16px' 
            }}>
              <ReactECharts 
                option={getChartOption()} 
                style={{ height: '250px' }}
                notMerge={true}
              />
            </div>

            {/* Key Moments */}
            <div style={{ 
              background: 'white', 
              borderRadius: '8px', 
              boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
              padding: '16px', 
              marginBottom: '16px' 
            }}>
              <h2 style={{ margin: '0 0 12px 0', fontSize: '16px', fontWeight: '600', color: '#1f2937' }}>
                ⭐ Key Moments
              </h2>
              <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
                {mockSummary.keyMoments.map((moment, index) => {
                  const colors = getMomentColor(moment.type);
                  return (
                    <div 
                      key={index}
                      style={{
                        padding: '10px',
                        background: colors.bg,
                        borderRadius: '6px',
                        borderLeft: `3px solid ${colors.border}`,
                        display: 'flex',
                        gap: '10px',
                        alignItems: 'flex-start'
                      }}
                    >
                      <span style={{ 
                        fontSize: '11px', 
                        fontWeight: '600', 
                        color: colors.text,
                        minWidth: '40px'
                      }}>
                        {moment.time}
                      </span>
                      <span style={{ fontSize: '13px', color: colors.text, flex: 1 }}>
                        {moment.description}
                      </span>
                    </div>
                  );
                })}
              </div>
            </div>

            {/* Full Transcript */}
            <div style={{ 
              background: 'white', 
              borderRadius: '8px', 
              boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
              padding: '16px' 
            }}>
              <h2 style={{ margin: '0 0 12px 0', fontSize: '16px', fontWeight: '600', color: '#1f2937' }}>
                💬 Full Transcript
              </h2>
              <div style={{ 
                maxHeight: '300px', 
                overflow: 'auto',
                display: 'flex',
                flexDirection: 'column',
                gap: '8px'
              }}>
                {mockSummary.speakerB.fullTranscript.map((segment, index) => (
                  <div 
                    key={index}
                    style={{
                      padding: '10px',
                      background: '#F9FAFB',
                      borderRadius: '6px',
                      fontSize: '13px'
                    }}
                  >
                    <span style={{ color: '#6b7280', fontWeight: '600', marginRight: '8px' }}>
                      [{segment.timestamp}]
                    </span>
                    <span style={{ color: '#1f2937' }}>{segment.text}</span>
                  </div>
                ))}
              </div>
            </div>
          </>
        )}
      </div>
    </div>
  );
};
