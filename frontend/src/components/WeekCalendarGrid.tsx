import React, { useRef, useState } from 'react';
import { type Project, type TimeBlock } from '../api';

interface WeekCalendarGridProps {
  weekDays: string[];
  blocks: TimeBlock[];
  projectMap: Map<string, Project>;
  onCreateRange: (date: string, startTime: string, endTime: string) => void;
}

const START_HOUR = 7;
const END_HOUR = 21;
const HOUR_HEIGHT = 56; // px per hour

function formatMinutes(totalMin: number): string {
  const h = Math.floor(totalMin / 60);
  const m = totalMin % 60;
  return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}`;
}

function formatDuration(mins: number): string {
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  if (h === 0) return `${m}m`;
  if (m === 0) return `${h}h`;
  return `${h}h ${m}m`;
}

function snap15(mins: number): number {
  return Math.round(mins / 15) * 15;
}

export const WeekCalendarGrid: React.FC<WeekCalendarGridProps> = ({
  weekDays,
  blocks,
  projectMap,
  onCreateRange,
}) => {
  const todayStr = new Date().toISOString().slice(0, 10);
  const now = new Date();
  const nowMins = now.getHours() * 60 + now.getMinutes();
  const nowTop = ((nowMins - START_HOUR * 60) / 60) * HOUR_HEIGHT;

  const [drag, setDrag] = useState<{
    day: string;
    startMin: number;
    endMin: number;
  } | null>(null);
  const draggingRef = useRef(false);

  const hours = Array.from({ length: END_HOUR - START_HOUR + 1 }, (_, i) => START_HOUR + i);

  function yToMinutes(clientY: number, rect: DOMRect): number {
    const relY = Math.max(0, Math.min(clientY - rect.top, (END_HOUR - START_HOUR + 1) * HOUR_HEIGHT));
    const rawMins = START_HOUR * 60 + (relY / HOUR_HEIGHT) * 60;
    return snap15(rawMins);
  }

  function handleMouseDown(day: string, e: React.MouseEvent<HTMLDivElement>) {
    if (e.button !== 0) return;
    const rect = e.currentTarget.getBoundingClientRect();
    const m = yToMinutes(e.clientY, rect);
    draggingRef.current = true;
    setDrag({ day, startMin: m, endMin: m + 30 });
  }

  function handleMouseMove(day: string, e: React.MouseEvent<HTMLDivElement>) {
    if (!draggingRef.current || !drag || drag.day !== day) return;
    const rect = e.currentTarget.getBoundingClientRect();
    const m = yToMinutes(e.clientY, rect);
    setDrag((prev) => (prev ? { ...prev, endMin: Math.max(prev.startMin + 15, m) } : null));
  }

  function handleMouseUp() {
    if (!draggingRef.current || !drag) return;
    draggingRef.current = false;
    const startMin = Math.min(drag.startMin, drag.endMin);
    const endMin = Math.max(drag.startMin, drag.endMin);
    if (endMin - startMin >= 15) {
      onCreateRange(drag.day, formatMinutes(startMin), formatMinutes(endMin));
    }
    setDrag(null);
  }

  return (
    <div className="toggl-cal-wrap" onMouseUp={handleMouseUp}>
      {/* Header row */}
      <div className="toggl-cal-header">
        <div className="toggl-time-gutter" />
        {weekDays.map((day) => {
          const d = new Date(day + 'T00:00:00');
          const dayNum = d.getDate();
          const dayName = d.toLocaleDateString('en-US', { weekday: 'short' });
          const isToday = day === todayStr;
          return (
            <div key={day} className="toggl-day-head">
              <span className={`toggl-day-num ${isToday ? 'today' : ''}`}>{dayNum}</span>
              <span className="toggl-day-name">{dayName}</span>
            </div>
          );
        })}
      </div>

      {/* Body grid */}
      <div className="toggl-cal-body">
        <div className="toggl-time-gutter">
          {hours.map((h) => (
            <div key={h} className="toggl-hour-label" style={{ height: HOUR_HEIGHT }}>
              {h === 12 ? '12:00 PM' : h > 12 ? `${h - 12}:00 PM` : `${h}:00 AM`}
            </div>
          ))}
        </div>

        {weekDays.map((day) => {
          const dayBlocks = blocks.filter((b) => b.work_date === day);
          const isToday = day === todayStr;
          return (
            <div
              key={day}
              className="toggl-day-col"
              style={{ height: hours.length * HOUR_HEIGHT }}
              onMouseDown={(e) => handleMouseDown(day, e)}
              onMouseMove={(e) => handleMouseMove(day, e)}
            >
              {hours.map((h) => (
                <div key={h} className="toggl-hour-cell" style={{ height: HOUR_HEIGHT }} />
              ))}

              {/* Current time line */}
              {isToday && nowTop >= 0 && nowTop <= hours.length * HOUR_HEIGHT && (
                <div className="toggl-now-line" style={{ top: nowTop }}>
                  <span className="toggl-now-dot" />
                </div>
              )}

              {/* Drag-to-create preview */}
              {drag && drag.day === day && (
                <div
                  className="toggl-drag-preview"
                  style={{
                    top: ((drag.startMin - START_HOUR * 60) / 60) * HOUR_HEIGHT,
                    height: Math.max(20, ((drag.endMin - drag.startMin) / 60) * HOUR_HEIGHT),
                  }}
                >
                  <div className="toggl-drag-title">Log time</div>
                  <div>{formatMinutes(drag.startMin)} – {formatMinutes(drag.endMin)}</div>
                  <div className="toggl-drag-dur">◷ {formatDuration(drag.endMin - drag.startMin)}</div>
                </div>
              )}

              {/* Existing time blocks */}
              {dayBlocks.map((b) => {
                const s = new Date(b.start_at);
                const e = new Date(b.end_at);
                const sMin = s.getHours() * 60 + s.getMinutes();
                const eMin = e.getHours() * 60 + e.getMinutes();
                const top = ((sMin - START_HOUR * 60) / 60) * HOUR_HEIGHT;
                const height = Math.max(24, ((eMin - sMin) / 60) * HOUR_HEIGHT);
                const proj = projectMap.get(b.project_id);
                return (
                  <div
                    key={b.id}
                    className="toggl-event-block"
                    style={{
                      top,
                      height,
                      borderLeftColor: proj?.color || '#b8338a',
                    }}
                    onMouseDown={(ev) => ev.stopPropagation()}
                  >
                    <strong>{b.activity}</strong>
                    <div className="toggl-event-meta">
                      {proj?.name || 'Project'} · {formatDuration(Math.max(1, eMin - sMin))}
                    </div>
                  </div>
                );
              })}
            </div>
          );
        })}
      </div>
    </div>
  );
};
