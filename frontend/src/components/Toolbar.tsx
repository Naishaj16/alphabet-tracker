import React from 'react';
import { type SavedView } from '../api';

interface ToolbarProps {
  savedViews?: SavedView[];
  onSelectView?: (view: SavedView) => void;
  onSaveView?: () => void;
  groupBy?: string;
  groupByOptions?: { value: string; label: string }[];
  onGroupByChange?: (val: string) => void;
  sortBy?: string;
  sortByOptions?: { value: string; label: string }[];
  onSortByChange?: (val: string) => void;
  dateLabel?: string;
  onPrevDate?: () => void;
  onNextDate?: () => void;
  views?: { value: string; label: string }[];
  activeView?: string;
  onViewChange?: (val: string) => void;
  rightSlot?: React.ReactNode;
}

export const Toolbar: React.FC<ToolbarProps> = ({
  savedViews,
  onSelectView,
  onSaveView,
  groupBy,
  groupByOptions,
  onGroupByChange,
  sortBy,
  sortByOptions,
  onSortByChange,
  dateLabel,
  onPrevDate,
  onNextDate,
  views,
  activeView,
  onViewChange,
  rightSlot,
}) => (
  <div className="toolbar">
    <div className="toolbar-left">
      {savedViews && (
        <div className="pill-group">
          <select
            className="pill-select"
            value=""
            onChange={(e) => {
              const v = savedViews.find((sv) => sv.id === e.target.value);
              if (v && onSelectView) onSelectView(v);
            }}
          >
            <option value="" disabled>
              Saved views ({savedViews.length})
            </option>
            {savedViews.map((v) => (
              <option key={v.id} value={v.id}>
                {v.name}
              </option>
            ))}
          </select>
          {onSaveView && (
            <button className="pill-btn" onClick={onSaveView} title="Save current view">
              Save
            </button>
          )}
        </div>
      )}

      {groupByOptions && onGroupByChange && (
        <label className="pill-control">
          <span className="pill-label">Group by:</span>
          <select
            className="pill-value"
            value={groupBy}
            onChange={(e) => onGroupByChange(e.target.value)}
          >
            {groupByOptions.map((o) => (
              <option key={o.value} value={o.value}>
                {o.label}
              </option>
            ))}
          </select>
        </label>
      )}

      {sortByOptions && onSortByChange && (
        <label className="pill-control">
          <span className="pill-label">Sort by:</span>
          <select
            className="pill-value"
            value={sortBy}
            onChange={(e) => onSortByChange(e.target.value)}
          >
            {sortByOptions.map((o) => (
              <option key={o.value} value={o.value}>
                {o.label}
              </option>
            ))}
          </select>
        </label>
      )}

      {dateLabel && (
        <div className="date-pager">
          <button className="icon-btn" onClick={onPrevDate} aria-label="Previous">
            ‹
          </button>
          <span className="date-label">{dateLabel}</span>
          <button className="icon-btn" onClick={onNextDate} aria-label="Next">
            ›
          </button>
        </div>
      )}
    </div>

    <div className="toolbar-right">
      {rightSlot}
      {views && onViewChange && (
        <div className="view-switcher">
          {views.map((v) => (
            <button
              key={v.value}
              className={`view-tab ${activeView === v.value ? 'active' : ''}`}
              onClick={() => onViewChange(v.value)}
            >
              {v.label}
            </button>
          ))}
        </div>
      )}
    </div>
  </div>
);
