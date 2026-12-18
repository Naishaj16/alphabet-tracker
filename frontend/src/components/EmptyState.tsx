import React from 'react';

interface EmptyStateProps {
  title: string;
  description: string;
  actionLabel?: string;
  onAction?: () => void;
}

export const EmptyState: React.FC<EmptyStateProps> = ({
  title,
  description,
  actionLabel,
  onAction,
}) => (
  <div className="empty-state">
    <div className="empty-illustration" aria-hidden="true">
      <svg width="72" height="72" viewBox="0 0 72 72" fill="none">
        <rect x="10" y="16" width="52" height="40" rx="8" fill="#fdf2f8" stroke="#b8338a" strokeWidth="2" />
        <path d="M22 30h28M22 38h18" stroke="#b8338a" strokeWidth="2.5" strokeLinecap="round" />
        <circle cx="54" cy="20" r="8" fill="#b8338a" />
        <path d="M54 16v8M50 20h8" stroke="#fff" strokeWidth="2" strokeLinecap="round" />
      </svg>
    </div>
    <h3>{title}</h3>
    <p>{description}</p>
    {actionLabel && onAction && (
      <button className="btn-primary" onClick={onAction}>
        {actionLabel}
      </button>
    )}
  </div>
);
