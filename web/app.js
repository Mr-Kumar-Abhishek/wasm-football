(() => {
  const PITCH_W = 900;
  const PITCH_H = 540;
  const GOAL_TOP = 195;
  const GOAL_BOTTOM = 345;
  const PHASES = ['PLAYING', 'GOAL P1!', 'GOAL P2!', 'GOLDEN GOAL!', 'FULL TIME'];

  let wasm = null;
  const keys = new Set();
  const touchState = {
    p1: { up: false, down: false, left: false, right: false, kick: false },
    p2: { up: false, down: false, left: false, right: false, kick: false },
  };
  let lastScoreSum = 0;

  const canvas = document.getElementById('pitchCanvas');
  const ctx = canvas.getContext('2d');
  const scoreP1El = document.getElementById('scoreP1');
  const scoreP2El = document.getElementById('scoreP2');
  const clockEl = document.getElementById('clockDisplay');
  const phaseEl = document.getElementById('phaseDisplay');
  const pad1El = document.getElementById('pad1Status');
  const pad2El = document.getElementById('pad2Status');

  function readGamepad(index) {
    const pads = navigator.getGamepads ? navigator.getGamepads() : [];
    const gp = pads[index];
    if (!gp) return null;
    let ax = gp.axes[0] || 0;
    let ay = gp.axes[1] || 0;
    // D-Pad buttons (standard mapping 12..15)
    if (gp.buttons[14]?.pressed) ax = -1;
    if (gp.buttons[15]?.pressed) ax = 1;
    if (gp.buttons[12]?.pressed) ay = -1;
    if (gp.buttons[13]?.pressed) ay = 1;
    const kick = Boolean(gp.buttons[0]?.pressed);
    const sprint = Boolean(gp.buttons[2]?.pressed || gp.buttons[7]?.pressed);
    const tackle = Boolean(gp.buttons[1]?.pressed || gp.buttons[5]?.pressed);
    const btns = (kick ? 1 : 0) | (sprint ? 2 : 0) | (tackle ? 4 : 0);
    return { ax, ay, btns, id: gp.id, gp };
  }

  function readPlayer1Input() {
    const gp = readGamepad(0);
    if (gp) {
      pad1El.textContent = `Connected: ${gp.id.slice(0, 26)}`;
      return gp;
    }
    pad1El.textContent = 'Disconnected (WASD + Space/Shift/F)';
    const ax = (keys.has('KeyD') || touchState.p1.right ? 1 : 0) - (keys.has('KeyA') || touchState.p1.left ? 1 : 0);
    const ay = (keys.has('KeyS') || touchState.p1.down ? 1 : 0) - (keys.has('KeyW') || touchState.p1.up ? 1 : 0);
    const kick = keys.has('Space') || touchState.p1.kick;
    const sprint = keys.has('ShiftLeft');
    const tackle = keys.has('KeyF');
    return { ax, ay, btns: (kick ? 1 : 0) | (sprint ? 2 : 0) | (tackle ? 4 : 0) };
  }

  function readPlayer2Input() {
    const gp = readGamepad(1);
    if (gp) {
      pad2El.textContent = `Connected: ${gp.id.slice(0, 26)}`;
      return gp;
    }
    pad2El.textContent = 'Disconnected (Arrows + Enter/RShift/.)';
    const ax = (keys.has('ArrowRight') || touchState.p2.right ? 1 : 0) - (keys.has('ArrowLeft') || touchState.p2.left ? 1 : 0);
    const ay = (keys.has('ArrowDown') || touchState.p2.down ? 1 : 0) - (keys.has('ArrowUp') || touchState.p2.up ? 1 : 0);
    const kick = keys.has('Enter') || touchState.p2.kick;
    const sprint = keys.has('ShiftRight');
    const tackle = keys.has('Period');
    return { ax, ay, btns: (kick ? 1 : 0) | (sprint ? 2 : 0) | (tackle ? 4 : 0) };
  }

  function rumbleBoth() {
    const pads = navigator.getGamepads ? navigator.getGamepads() : [];
    for (const i of [0, 1]) {
      const act = pads[i]?.vibrationActuator;
      if (act && act.playEffect) {
        act.playEffect('dual-rumble', { duration: 220, strongMagnitude: 0.7, weakMagnitude: 0.4 }).catch(() => {});
      }
    }
  }

  function drawPitch() {
    // Alternating grass stripes
    for (let i = 0; i < 10; i++) {
      ctx.fillStyle = i % 2 === 0 ? '#1b5e20' : '#2e7d32';
      ctx.fillRect(i * 90, 0, 90, PITCH_H);
    }
    ctx.strokeStyle = 'rgba(255,255,255,0.8)';
    ctx.lineWidth = 3;
    ctx.strokeRect(2, 2, PITCH_W - 4, PITCH_H - 4);
    ctx.beginPath();
    ctx.moveTo(PITCH_W / 2, 0);
    ctx.lineTo(PITCH_W / 2, PITCH_H);
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(PITCH_W / 2, PITCH_H / 2, 70, 0, Math.PI * 2);
    ctx.stroke();

    // Penalty boxes & goals
    ctx.strokeRect(0, 130, 110, 280);
    ctx.strokeRect(PITCH_W - 110, 130, 110, 280);
    ctx.fillStyle = 'rgba(239,68,68,0.35)';
    ctx.fillRect(0, GOAL_TOP, 8, GOAL_BOTTOM - GOAL_TOP);
    ctx.fillStyle = 'rgba(59,130,246,0.35)';
    ctx.fillRect(PITCH_W - 8, GOAL_TOP, 8, GOAL_BOTTOM - GOAL_TOP);
  }

  function drawPlayer(x, y, fx, fy, stamina, color, label) {
    ctx.fillStyle = color;
    ctx.beginPath();
    ctx.arc(x, y, 18, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = '#0e1117';
    ctx.lineWidth = 3;
    ctx.stroke();

    // Facing indicator
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.arc(x + fx * 10, y + fy * 10, 4, 0, Math.PI * 2);
    ctx.fill();

    ctx.font = 'bold 11px system-ui';
    ctx.textAlign = 'center';
    ctx.fillText(label, x, y + 4);

    // Stamina bar above player
    ctx.fillStyle = 'rgba(0,0,0,0.5)';
    ctx.fillRect(x - 16, y - 28, 32, 4);
    ctx.fillStyle = '#22c55e';
    ctx.fillRect(x - 16, y - 28, (32 * stamina) / 100, 4);
  }

  function frame() {
    if (wasm) {
      const p1 = readPlayer1Input();
      const p2 = readPlayer2Input();
      wasm.fb_step(p1.ax, p1.ay, p1.btns, p2.ax, p2.ay, p2.btns);

      const s1 = wasm.fb_score_p1();
      const s2 = wasm.fb_score_p2();
      if (s1 + s2 > lastScoreSum) {
        lastScoreSum = s1 + s2;
        rumbleBoth();
      }
      scoreP1El.textContent = String(s1);
      scoreP2El.textContent = String(s2);

      const secs = wasm.fb_time_secs();
      const mm = String(Math.floor(secs / 60)).padStart(2, '0');
      const ss = String(secs % 60).padStart(2, '0');
      clockEl.textContent = `${mm}:${ss}`;

      const phase = wasm.fb_phase();
      const winner = wasm.fb_winner();
      phaseEl.textContent = winner > 0 ? `P${winner} WINS!` : PHASES[phase] || 'PLAYING';

      drawPitch();
      drawPlayer(wasm.fb_p1_x(), wasm.fb_p1_y(), wasm.fb_p1_fx(), wasm.fb_p1_fy(), wasm.fb_p1_stamina(), '#ef4444', 'P1');
      drawPlayer(wasm.fb_p2_x(), wasm.fb_p2_y(), wasm.fb_p2_fx(), wasm.fb_p2_fy(), wasm.fb_p2_stamina(), '#3b82f6', 'P2');

      // Ball
      const bx = wasm.fb_ball_x();
      const by = wasm.fb_ball_y();
      ctx.fillStyle = '#ffffff';
      ctx.beginPath();
      ctx.arc(bx, by, 11, 0, Math.PI * 2);
      ctx.fill();
      ctx.strokeStyle = '#111827';
      ctx.lineWidth = 2.5;
      ctx.stroke();
    }
    requestAnimationFrame(frame);
  }

  window.addEventListener('keydown', (e) => {
    if (['Space', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(e.code)) {
      e.preventDefault();
    }
    keys.add(e.code);
  });
  window.addEventListener('keyup', (e) => keys.delete(e.code));

  document.querySelectorAll('[data-touch]').forEach((btn) => {
    const [who, act] = btn.dataset.touch.split(':');
    const set = (v) => { touchState[who][act] = v; };
    btn.addEventListener('pointerdown', (e) => { e.preventDefault(); set(true); });
    btn.addEventListener('pointerup', () => set(false));
    btn.addEventListener('pointercancel', () => set(false));
    btn.addEventListener('pointerleave', () => set(false));
  });

  document.getElementById('btnReset').addEventListener('click', () => {
    if (wasm) {
      wasm.fb_init();
      lastScoreSum = 0;
    }
  });

  async function boot() {
    const res = await fetch('./pkg/football_wasm.wasm');
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasm = instance.exports;
    wasm.fb_init();
    requestAnimationFrame(frame);
  }

  boot().catch((err) => {
    phaseEl.textContent = `WASM ERROR: ${err.message}`;
  });
})();
