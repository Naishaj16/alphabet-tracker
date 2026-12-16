const todayStr = new Date().toISOString().split('T')[0];
document.getElementById('calendar-date').value = todayStr;

let timeBlocks = [
  { id: 1, staff: 'Anita Sharma', date: todayStr, start: '08:00', end: '09:00', category: 'Teaching', activity: 'Grade 5-A Mathematics — Fractions', cutoff: false },
  { id: 2, staff: 'Anita Sharma', date: todayStr, start: '10:00', end: '11:00', category: 'Lesson Prep', activity: 'Prepare Science Lab Worksheet', cutoff: false },
  { id: 3, staff: 'Rahul Verma', date: '2026-12-12', start: '09:00', end: '10:00', category: 'Teaching', activity: 'Grade 7-A Science — Photosynthesis', cutoff: true }
];

let isAuthenticated = false;

function navigate(route) {
  if (!isAuthenticated && route !== 'login') {
    route = 'login';
  }
  document.getElementById('view-login').classList.toggle('active', !isAuthenticated);
  document.getElementById('app-shell').classList.toggle('hidden', !isAuthenticated);

  document.querySelectorAll('.view').forEach(v => v.classList.remove('active'));
  document.querySelectorAll('.nav-btn').forEach(b => b.classList.remove('active'));

  if (isAuthenticated) {
    const targetView = document.getElementById(`view-${route}`);
    if (targetView) targetView.classList.add('active');

    const navBtn = document.querySelector(`.nav-btn[data-route="${route}"]`);
    if (navBtn) navBtn.classList.add('active');

    if (route === 'calendar') renderCalendar();
    if (route === 'team') renderTeamLogs();
    if (route === 'dashboard') renderDashboard();
  }
}

function changeSimulatedRole(role) {
  const labels = {
    staff: 'Anita Sharma',
    manager: 'Priya Menon',
    admin: 'Dr. Rao'
  };
  document.getElementById('current-user-label').textContent = labels[role];
}

function simulateGoogleLogin() {
  isAuthenticated = true;
  navigate('dashboard');
}

function logout() {
  isAuthenticated = false;
  navigate('login');
}

function renderCalendar() {
  const grid = document.getElementById('calendar-grid');
  const selectedDate = document.getElementById('calendar-date').value;
  const dayBlocks = timeBlocks.filter(b => b.date === selectedDate);

  let html = '';
  for (let h = 0; h < 24; h++) {
    const hourStr = String(h).padStart(2, '0') + ':00';
    const matching = dayBlocks.filter(b => b.start.startsWith(String(h).padStart(2, '0')));
    const pills = matching.map(b => `
      <div class="time-block-pill ${b.cutoff ? 'cutoff' : ''}">
        <span><strong>${b.start}–${b.end}</strong> [${b.category}] ${b.activity}</span>
        <span>
          ${b.cutoff ? '<span class="badge cutoff">edited_after_cutoff</span>' : ''}
          <button class="close-btn" style="font-size:1rem" onclick="deleteBlock(${b.id})" title="Delete">&times;</button>
        </span>
      </div>
    `).join('');

    html += `<div class="hour-label">${hourStr}</div><div class="hour-slot">${pills}</div>`;
  }
  grid.innerHTML = html;
}

function openBlockModal() {
  document.getElementById('block-error').classList.add('hidden');
  document.getElementById('block-modal').classList.remove('hidden');
}

function closeBlockModal() {
  document.getElementById('block-modal').classList.add('hidden');
}

function saveTimeBlock(e) {
  e.preventDefault();
  const date = document.getElementById('calendar-date').value;
  const start = document.getElementById('block-start').value;
  const end = document.getElementById('block-end').value;
  const category = document.getElementById('block-category').value;
  const activity = document.getElementById('block-activity').value;
  const errEl = document.getElementById('block-error');

  if (end <= start) {
    errEl.textContent = 'End time must be after start time.';
    errEl.classList.remove('hidden');
    return;
  }

  const overlap = timeBlocks.some(b => b.date === date && !(end <= b.start || start >= b.end));
  if (overlap) {
    errEl.textContent = '409 Conflict: Time block overlaps an existing entry.';
    errEl.classList.remove('hidden');
    return;
  }

  const isPast = date < todayStr;
  timeBlocks.push({
    id: Date.now(),
    staff: 'Anita Sharma',
    date,
    start,
    end,
    category,
    activity,
    cutoff: isPast
  });

  closeBlockModal();
  navigate('login');
}

function deleteBlock(id) {
  timeBlocks = timeBlocks.filter(b => b.id !== id);
  navigate('login');
}

function renderTeamLogs() {
  const filter = document.getElementById('team-filter').value;
  const rows = timeBlocks.filter(b => filter === 'all' || b.staff === filter);
  document.getElementById('team-table-body').innerHTML = rows.map(b => `
    <tr>
      <td><strong>${b.staff}</strong></td>
      <td>${b.date}</td>
      <td>${b.start} – ${b.end}</td>
      <td>${b.category}</td>
      <td>${b.activity}</td>
      <td>${b.cutoff ? '<span class="badge cutoff">edited_after_cutoff</span>' : '<span class="badge ok">On Time</span>'}</td>
    </tr>
  `).join('');
}

function loadSampleCsv() {
  document.getElementById('csv-input').value =
`employee_id,email,name,role,manager_employee_id,expected_daily_minutes
E001,rao@alphabet.school,Dr. Rao,admin,,480
E002,priya@alphabet.school,Priya Menon,manager,E001,480
E003,anita@alphabet.school,Anita Sharma,staff,E002,480
E004,bad-email,Invalid Row,staff,E999,480`;
}

function previewCsv() {
  const lines = document.getElementById('csv-input').value.trim().split('\n').slice(1);
  let valid = 0, errors = 0;
  const tbody = document.getElementById('csv-preview-body');
  tbody.innerHTML = lines.map((line, i) => {
    const [empId, email, name, role, mgr] = line.split(',');
    const isOk = email && email.includes('@alphabet.school');
    if (isOk) valid++; else errors++;
    return `
      <tr>
        <td>${i + 2}</td>
        <td>${empId || ''}</td>
        <td>${email || ''}</td>
        <td>${role || ''}</td>
        <td>${mgr || '—'}</td>
        <td><span class="badge ${isOk ? 'ok' : 'err'}">${isOk ? 'Valid' : 'Invalid Email'}</span></td>
      </tr>
    `;
  }).join('');

  document.getElementById('csv-summary-badge').textContent = `${valid} Valid • ${errors} Errors`;
  document.getElementById('csv-summary-badge').className = `badge ${errors ? 'cutoff' : 'ok'}`;
  document.getElementById('csv-preview-card').classList.remove('hidden');
  document.getElementById('commit-csv-btn').disabled = valid === 0;
}

function commitCsv() {
  alert('Valid staff rows committed to PostgreSQL (cycle detection passed).');
  document.getElementById('commit-csv-btn').disabled = true;
}

function renderDashboard() {
  const categories = [
    { name: 'Teaching', pct: 58 },
    { name: 'Lesson Prep', pct: 22 },
    { name: 'Grading', pct: 12 },
    { name: 'Admin / Duty', pct: 8 }
  ];
  document.getElementById('category-bars').innerHTML = categories.map(c => `
    <div class="bar-row">
      <span class="bar-label">${c.name}</span>
      <div class="bar-track"><div class="bar-fill" style="width:${c.pct}%"></div></div>
      <span>${c.pct}%</span>
    </div>
  `).join('');

  document.getElementById('dashboard-recent-body').innerHTML = timeBlocks.map(b => `
    <tr>
      <td><strong>${b.staff}</strong></td>
      <td>${b.category}</td>
      <td>${b.start}–${b.end}</td>
      <td>${b.cutoff ? '<span class="badge cutoff">edited_after_cutoff</span>' : '<span class="badge ok">On Time</span>'}</td>
    </tr>
  `).join('');
}

function exportCsv() {
  const csv = 'staff,date,start,end,category,activity,edited_after_cutoff\n' +
    timeBlocks.map(b => `${b.staff},${b.date},${b.start},${b.end},${b.category},"${b.activity}",${b.cutoff}`).join('\n');
  const blob = new Blob([csv], { type: 'text/csv' });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = 'alphabet-tracker-export.csv';
  a.click();
}

navigate('login');
