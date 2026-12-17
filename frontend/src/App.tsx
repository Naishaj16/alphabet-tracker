import { useEffect, useState } from 'react';
import {
  api,
  type AiInsightsResponse,
  type Category,
  type ImportPreviewResponse,
  type ProductivityResponse,
  type StaffUser,
  type SupportTicket,
  type TeamLog,
  type TimeBlock,
} from './api';

type Route = 'calendar' | 'team' | 'import' | 'dashboard' | 'tickets';

export default function App() {
  const [user, setUser] = useState<StaffUser | null>(null);
  const [loading, setLoading] = useState(true);
  const [route, setRoute] = useState<Route>('calendar');
  const [error, setError] = useState<string | null>(null);

  const today = new Date().toISOString().slice(0, 10);
  const [date, setDate] = useState(today);
  const [categories, setCategories] = useState<Category[]>([]);
  const [blocks, setBlocks] = useState<TimeBlock[]>([]);
  const [teamLogs, setTeamLogs] = useState<TeamLog[]>([]);
  const [productivity, setProductivity] = useState<ProductivityResponse | null>(null);
  const [aiInsights, setAiInsights] = useState<AiInsightsResponse | null>(null);
  const [tickets, setTickets] = useState<SupportTicket[]>([]);

  const [activity, setActivity] = useState('');
  const [startHour, setStartHour] = useState('09:00');
  const [endHour, setEndHour] = useState('10:00');
  const [categoryId, setCategoryId] = useState('');

  const [csvFile, setCsvFile] = useState<File | null>(null);
  const [preview, setPreview] = useState<ImportPreviewResponse | null>(null);

  const [ticketDesc, setTicketDesc] = useState('');

  useEffect(() => {
    api
      .me()
      .then((res) => setUser(res.staff))
      .catch(() => setUser(null))
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    if (!user) return;
    api.listCategories().then((cats) => {
      setCategories(cats);
      if (cats.length > 0 && !categoryId) setCategoryId(cats[0].id);
    }).catch(() => {});
  }, [user, categoryId]);

  useEffect(() => {
    if (!user) return;
    setError(null);
    if (route === 'calendar') {
      api.listTimeBlocks(date, date).then(setBlocks).catch((e: Error) => setError(e.message));
    } else if (route === 'team') {
      api.teamLogs(date, date).then(setTeamLogs).catch((e: Error) => setError(e.message));
    } else if (route === 'dashboard') {
      api.productivity(date, date).then(setProductivity).catch((e: Error) => setError(e.message));
      api.aiInsights(date, date).then(setAiInsights).catch(() => {});
    } else if (route === 'tickets') {
      api.listTickets().then(setTickets).catch((e: Error) => setError(e.message));
    }
  }, [user, route, date]);

  if (loading) {
    return <div className="login-screen active"><p className="muted">Loading...</p></div>;
  }

  if (!user) {
    return (
      <section id="view-login" className="login-screen active">
        <div className="login-card card">
          <div className="logo large">A</div>
          <h2>Sign in to Alphabet Tracker</h2>
          <p className="muted">
            Use your <strong>@alphabet.school</strong> Google Workspace account to continue.
          </p>
          <a className="btn google-btn" href="/api/auth/google">
            <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true" style={{ marginRight: 8, verticalAlign: 'middle' }}>
              <path fill="#4285F4" d="M23.745 12.27c0-.7-.06-1.4-.19-2.07H12v4.51h6.6c-.29 1.52-1.14 2.82-2.4 3.68v3.05h3.88c2.27-2.09 3.665-5.17 3.665-9.17z" />
              <path fill="#34A853" d="M12 24c3.24 0 5.95-1.08 7.93-2.91l-3.88-3.05c-1.08.72-2.45 1.16-4.05 1.16-3.12 0-5.77-2.11-6.72-4.96H1.29v3.14C3.26 21.3 7.31 24 12 24z" />
              <path fill="#FBBC05" d="M5.28 14.24c-.24-.72-.38-1.49-.38-2.24s.14-1.52.38-2.24V6.62H1.29C.47 8.24 0 10.06 0 12s.47 3.76 1.29 5.38l3.99-3.14z" />
              <path fill="#EA4335" d="M12 4.75c1.77 0 3.35.61 4.6 1.8l3.42-3.42C17.95 1.19 15.24 0 12 0 7.31 0 3.26 2.7 1.29 6.62l3.99 3.14c.95-2.85 3.6-4.96 6.72-4.96z" />
            </svg>
            Sign in with Google
          </a>
          <p className="hint">Protected by Alphabet School SSO</p>
        </div>
      </section>
    );
  }

  async function handleCreateBlock(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    try {
      const created = await api.createTimeBlock({
        start_at: `${date}T${startHour}:00+05:30`,
        end_at: `${date}T${endHour}:00+05:30`,
        activity,
        category_id: categoryId,
      });
      setBlocks((prev) => [...prev, created]);
      setActivity('');
    } catch (err) {
      setError((err as Error).message);
    }
  }

  async function handlePreviewCsv() {
    if (!csvFile) return;
    setError(null);
    try {
      setPreview(await api.importPreview(csvFile));
    } catch (err) {
      setError((err as Error).message);
    }
  }

  async function handleCommitCsv() {
    if (!csvFile || !preview) return;
    setError(null);
    try {
      await api.importCommit(csvFile, preview.payload_hash);
      setPreview(null);
      setCsvFile(null);
    } catch (err) {
      setError((err as Error).message);
    }
  }

  async function handleCreateTicket(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    try {
      const created = await api.createTicket({ route, description: ticketDesc });
      setTickets((prev) => [created, ...prev]);
      setTicketDesc('');
    } catch (err) {
      setError((err as Error).message);
    }
  }

  return (
    <div id="app-shell" className="app-shell">
      <aside className="sidebar no-print">
        <div className="sidebar-brand">
          <span className="logo">A</span>
          <div>
            <h1>Alphabet Tracker</h1>
            <p className="subtitle">IST (Asia/Kolkata)</p>
          </div>
        </div>
        <nav className="sidebar-nav">
          <button className={`nav-btn ${route === 'calendar' ? 'active' : ''}`} onClick={() => setRoute('calendar')}>
            Time Calendar
          </button>
          {(user.role === 'manager' || user.role === 'admin') && (
            <button className={`nav-btn ${route === 'team' ? 'active' : ''}`} onClick={() => setRoute('team')}>
              Team Logs
            </button>
          )}
          {user.role === 'admin' && (
            <>
              <button className={`nav-btn ${route === 'dashboard' ? 'active' : ''}`} onClick={() => setRoute('dashboard')}>
                Dashboard
              </button>
              <button className={`nav-btn ${route === 'import' ? 'active' : ''}`} onClick={() => setRoute('import')}>
                Import Staff
              </button>
              <button className={`nav-btn ${route === 'tickets' ? 'active' : ''}`} onClick={() => setRoute('tickets')}>
                Bug Tickets
              </button>
            </>
          )}
        </nav>
        <div className="sidebar-footer">
          <div className="user-info">
            <strong>{user.name}</strong>
            <span className="muted">Role: {user.role}</span>
          </div>
          <button className="btn secondary full-width" onClick={() => api.logout().then(() => setUser(null))}>
            Sign Out
          </button>
        </div>
      </aside>

      <main className="main-content">
        {error && <div className="card" style={{ borderColor: '#ef4444', marginBottom: 16 }}>{error}</div>}

        {route === 'calendar' && (
          <section className="view active">
            <div className="toolbar">
              <h2>Time Calendar</h2>
              <input type="date" value={date} onChange={(e) => setDate(e.target.value)} />
            </div>
            <form className="card" onSubmit={handleCreateBlock} style={{ marginBottom: 16 }}>
              <input type="time" value={startHour} onChange={(e) => setStartHour(e.target.value)} required />
              <input type="time" value={endHour} onChange={(e) => setEndHour(e.target.value)} required />
              <select value={categoryId} onChange={(e) => setCategoryId(e.target.value)}>
                {categories.map((c) => (
                  <option key={c.id} value={c.id}>{c.name}</option>
                ))}
              </select>
              <input
                type="text"
                placeholder="Activity description"
                value={activity}
                onChange={(e) => setActivity(e.target.value)}
                required
              />
              <button className="btn primary" type="submit">Log Block</button>
            </form>
            <div className="card">
              {blocks.map((b) => (
                <div key={b.id} style={{ display: 'flex', justifyContent: 'space-between', padding: '8px 0' }}>
                  <span>
                    {b.start_at} – {b.end_at}: {b.activity}{' '}
                    {b.edited_after_cutoff && <span className="badge warning">Edited after cutoff</span>}
                  </span>
                  <button
                    className="btn secondary"
                    onClick={() => api.deleteTimeBlock(b.id).then(() => setBlocks((p) => p.filter((x) => x.id !== b.id)))}
                  >
                    Delete
                  </button>
                </div>
              ))}
            </div>
          </section>
        )}

        {route === 'team' && (
          <section className="view active">
            <h2>Team Logs</h2>
            <div className="card">
              {teamLogs.map((l) => (
                <div key={l.id} style={{ padding: '6px 0' }}>
                  <strong>{l.staff_name}</strong> ({l.category_name}): {l.activity}
                </div>
              ))}
            </div>
          </section>
        )}

        {route === 'dashboard' && productivity && (
          <section className="view active">
            <div className="toolbar">
              <h2>Productivity Dashboard</h2>
              <div className="toolbar-actions no-print">
                <a className="btn secondary" href={`/api/admin/export?from=${date}&to=${date}`}>Export CSV</a>
                <button className="btn primary" onClick={() => window.print()}>Print / Save PDF</button>
              </div>
            </div>
            <div className="kpi-grid">
              <div className="kpi-card">
                <span className="kpi-label">Active Staff</span>
                <strong className="kpi-value">{productivity.active_staff_count}</strong>
              </div>
              <div className="kpi-card">
                <span className="kpi-label">Logged Minutes</span>
                <strong className="kpi-value">{productivity.logged_minutes}</strong>
              </div>
              <div className="kpi-card">
                <span className="kpi-label">Expected Minutes</span>
                <strong className="kpi-value">{productivity.expected_minutes}</strong>
              </div>
              <div className="kpi-card">
                <span className="kpi-label">Post-Cutoff Edits</span>
                <strong className="kpi-value warning">{productivity.post_cutoff_edits}</strong>
              </div>
            </div>
            {aiInsights && (
              <div className="card" style={{ marginTop: 16 }}>
                <h3>
                  Productivity Trend: {aiInsights.trend.toUpperCase()} ({aiInsights.trend_delta_percent}%)
                </h3>
                <ul>
                  {aiInsights.advisory_insights.map((ins, i) => (
                    <li key={i}>{ins}</li>
                  ))}
                </ul>
                {aiInsights.human_review_required && (
                  <p className="muted">Advisory only — human-in-the-loop review required.</p>
                )}
              </div>
            )}
          </section>
        )}

        {route === 'import' && (
          <section className="view active">
            <h2>Import Staff CSV</h2>
            <div className="card">
              <input type="file" accept=".csv" onChange={(e) => setCsvFile(e.target.files?.[0] ?? null)} />
              <button className="btn secondary" onClick={handlePreviewCsv}>Preview</button>
              {preview && (
                <div>
                  <p>Valid rows: {preview.valid_count}, Errors: {preview.errors.length}</p>
                  {preview.errors.length === 0 && (
                    <button className="btn primary" onClick={handleCommitCsv}>Commit Import</button>
                  )}
                </div>
              )}
            </div>
          </section>
        )}

        {route === 'tickets' && (
          <section className="view active">
            <h2>Admin Bug Reporter & Tickets</h2>
            <form className="card" onSubmit={handleCreateTicket} style={{ marginBottom: 16 }}>
              <p className="muted">1. Reproduce issue &rarr; 2. Add note &rarr; 3. Submit</p>
              <input
                type="text"
                placeholder="Describe the issue"
                value={ticketDesc}
                onChange={(e) => setTicketDesc(e.target.value)}
                required
              />
              <button className="btn primary" type="submit">Submit Ticket</button>
            </form>
            <div className="card">
              {tickets.map((t) => (
                <div key={t.id} style={{ display: 'flex', justifyContent: 'space-between', padding: '8px 0' }}>
                  <span>[{t.status}] {t.route}: {t.description}</span>
                  <button
                    className="btn secondary"
                    onClick={() => navigator.clipboard.writeText(JSON.stringify(t, null, 2))}
                  >
                    Copy Debug Bundle
                  </button>
                </div>
              ))}
            </div>
          </section>
        )}
      </main>
    </div>
  );
}
