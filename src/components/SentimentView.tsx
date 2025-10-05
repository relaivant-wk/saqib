// SentimentView.tsx - Real-time sentiment analysis with chart visualization

import React, { useState, useEffect } from 'react';
import ReactECharts from 'echarts-for-react';
import { listen } from '@tauri-apps/api/event';

interface SentimentScore {
  positive: number;
  negative: number;
  neutral: number;
  compound: number;
}

interface SentimentDataPoint {
  timestamp: number;
  positive: number;
  negative: number;
  neutral: number;
  compound: number;
  text?: string;
}

export const SentimentView: React.FC = () => {
  const [sentimentData, setSentimentData] = useState<SentimentDataPoint[]>([]);
  const [isActive, setIsActive] = useState(false);

  useEffect(() => {
    // Listen for transcript segments with sentiment data
    const unlisten = listen<any>('transcript-segment', (event) => {
      const segment = event.payload;
      
      // For now, we'll create mock sentiment data based on transcript
      // In production, this would come from actual sentiment analysis
      const mockSentiment = analyzeMockSentiment(segment.text);
      
      const dataPoint: SentimentDataPoint = {
        timestamp: segment.start_time * 1000, // Convert to milliseconds
        positive: mockSentiment.positive,
        negative: mockSentiment.negative,
        neutral: mockSentiment.neutral,
        compound: mockSentiment.compound,
        text: segment.text
      };

      setSentimentData(prev => [...prev, dataPoint]);
      setIsActive(true);
    });

    return () => {
      unlisten.then(fn => fn());
    };
  }, []);

  // Mock sentiment analysis (replace with real analysis later)
  const analyzeMockSentiment = (text: string): SentimentScore => {
    // Simple keyword-based mock sentiment
    const lowerText = text.toLowerCase();
    
    const positiveWords = ['good', 'great', 'excellent', 'happy', 'love', 'wonderful', 'amazing', 'perfect', 'yes', 'agree'];
    const negativeWords = ['bad', 'terrible', 'awful', 'hate', 'wrong', 'problem', 'issue', 'concern', 'no', 'disagree'];
    
    let positiveCount = 0;
    let negativeCount = 0;
    
    positiveWords.forEach(word => {
      if (lowerText.includes(word)) positiveCount++;
    });
    
    negativeWords.forEach(word => {
      if (lowerText.includes(word)) negativeCount++;
    });
    
    const total = positiveCount + negativeCount;
    const positive = total > 0 ? positiveCount / total : 0;
    const negative = total > 0 ? negativeCount / total : 0;
    const neutral = 1 - positive - negative;
    const compound = positive - negative;
    
    return { positive, negative, neutral, compound };
  };

  const getChartOption = () => {
    return {
      title: {
        text: 'Sentiment Analysis Over Time',
        left: 'center',
        textStyle: {
          fontSize: 18,
          fontWeight: 600
        }
      },
      tooltip: {
        trigger: 'axis',
        formatter: (params: any) => {
          if (!params || params.length === 0) return '';
          const timeInSeconds = Math.round(params[0].data[0] / 1000);
          let result = `Time: ${timeInSeconds}s<br/>`;
          params.forEach((param: any) => {
            result += `${param.seriesName}: ${param.data[1].toFixed(3)}<br/>`;
          });
          return result;
        }
      },
      legend: {
        data: ['Positive', 'Negative', 'Neutral', 'Compound'],
        bottom: 10
      },
      grid: {
        left: '3%',
        right: '4%',
        bottom: '15%',
        containLabel: true
      },
      xAxis: {
        type: 'value',
        name: 'Time (seconds)',
        axisLabel: {
          formatter: (value: number) => `${Math.round(value / 1000)}s`
        },
        min: function(value: any) {
          return Math.max(0, value.min);
        }
      },
      yAxis: {
        type: 'value',
        name: 'Sentiment Score',
        min: -1,
        max: 1
      },
      series: [
        {
          name: 'Positive',
          type: 'line',
          data: sentimentData.map(d => [d.timestamp, d.positive]),
          itemStyle: { color: '#10B981' },
          lineStyle: { width: 2 },
          smooth: true
        },
        {
          name: 'Negative',
          type: 'line',
          data: sentimentData.map(d => [d.timestamp, d.negative]),
          itemStyle: { color: '#EF4444' },
          lineStyle: { width: 2 },
          smooth: true
        },
        {
          name: 'Neutral',
          type: 'line',
          data: sentimentData.map(d => [d.timestamp, d.neutral]),
          itemStyle: { color: '#6B7280' },
          lineStyle: { width: 2 },
          smooth: true
        },
        {
          name: 'Compound',
          type: 'line',
          data: sentimentData.map(d => [d.timestamp, d.compound]),
          itemStyle: { color: '#3B82F6' },
          lineStyle: { width: 3 },
          smooth: true
        }
      ]
    };
  };

  const latestSentiment = sentimentData.length > 0 ? sentimentData[sentimentData.length - 1] : null;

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
            <div style={{ fontSize: '32px' }}>😊</div>
            <div>
              <h1 style={{ margin: '0 0 4px 0', fontSize: '24px', fontWeight: 'bold', color: '#1f2937' }}>
                Sentiment Analysis
              </h1>
              <p style={{ margin: 0, color: '#6b7280', fontSize: '14px' }}>
                Real-time emotional tone tracking throughout the conversation
              </p>
            </div>
          </div>
        </div>

        {!isActive && (
          <div style={{ 
            background: 'white', 
            borderRadius: '8px', 
            boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
            padding: '40px',
            textAlign: 'center',
            color: '#6b7280'
          }}>
            <div style={{ fontSize: '48px', marginBottom: '16px' }}>📊</div>
            <p>Waiting for conversation to start...</p>
            <p style={{ fontSize: '14px', marginTop: '8px' }}>
              Sentiment analysis will appear here as people speak
            </p>
          </div>
        )}

        {isActive && (
          <>
            {/* Info Panel */}
            <div style={{ 
              background: 'rgba(147, 51, 234, 0.1)', 
              borderRadius: '8px', 
              padding: '16px',
              marginBottom: '20px',
              border: '1px solid rgba(147, 51, 234, 0.2)'
            }}>
              <p style={{ margin: 0, fontSize: '14px', color: '#581c87' }}>
                <strong>Real-time sentiment analysis</strong> tracks emotional tone over the conversation.
                The <strong>compound score</strong> ranges from -1 (most negative) to +1 (most positive).
              </p>
            </div>

            {/* Chart */}
            <div style={{ 
              background: 'white', 
              borderRadius: '8px', 
              boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
              padding: '20px',
              marginBottom: '20px'
            }}>
              <ReactECharts 
                option={getChartOption()} 
                style={{ height: '400px' }}
                notMerge={true}
                lazyUpdate={true}
              />
            </div>

            {/* Current Sentiment Summary */}
            {latestSentiment && (
              <div style={{ 
                background: 'white', 
                borderRadius: '8px', 
                boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
                padding: '20px'
              }}>
                <h2 style={{ margin: '0 0 16px 0', fontSize: '18px', fontWeight: '600', color: '#1f2937' }}>
                  Current Sentiment
                </h2>
                <div style={{ 
                  display: 'grid', 
                  gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', 
                  gap: '16px' 
                }}>
                  <div style={{ 
                    padding: '12px', 
                    borderRadius: '6px', 
                    boxShadow: '0 1px 3px rgba(0, 0, 0, 0.1)',
                    borderLeft: '4px solid #10B981'
                  }}>
                    <div style={{ fontSize: '12px', color: '#6b7280', marginBottom: '4px' }}>Positive</div>
                    <div style={{ fontSize: '20px', fontWeight: '600', color: '#10B981' }}>
                      {latestSentiment.positive.toFixed(3)}
                    </div>
                  </div>
                  <div style={{ 
                    padding: '12px', 
                    borderRadius: '6px', 
                    boxShadow: '0 1px 3px rgba(0, 0, 0, 0.1)',
                    borderLeft: '4px solid #EF4444'
                  }}>
                    <div style={{ fontSize: '12px', color: '#6b7280', marginBottom: '4px' }}>Negative</div>
                    <div style={{ fontSize: '20px', fontWeight: '600', color: '#EF4444' }}>
                      {latestSentiment.negative.toFixed(3)}
                    </div>
                  </div>
                  <div style={{ 
                    padding: '12px', 
                    borderRadius: '6px', 
                    boxShadow: '0 1px 3px rgba(0, 0, 0, 0.1)',
                    borderLeft: '4px solid #6B7280'
                  }}>
                    <div style={{ fontSize: '12px', color: '#6b7280', marginBottom: '4px' }}>Neutral</div>
                    <div style={{ fontSize: '20px', fontWeight: '600', color: '#6B7280' }}>
                      {latestSentiment.neutral.toFixed(3)}
                    </div>
                  </div>
                  <div style={{ 
                    padding: '12px', 
                    borderRadius: '6px', 
                    boxShadow: '0 1px 3px rgba(0, 0, 0, 0.1)',
                    borderLeft: '4px solid #3B82F6'
                  }}>
                    <div style={{ fontSize: '12px', color: '#6b7280', marginBottom: '4px' }}>Compound</div>
                    <div style={{ fontSize: '20px', fontWeight: '600', color: '#3B82F6' }}>
                      {latestSentiment.compound.toFixed(3)}
                    </div>
                  </div>
                </div>
              </div>
            )}
          </>
        )}
      </div>
    </div>
  );
};
