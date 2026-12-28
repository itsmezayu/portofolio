// Decorative cursor wake. No animation frames are scheduled while idle.
(() => {
  const canvas = document.querySelector('.particles');
  const ctx = canvas.getContext('2d');
  const hero = canvas.parentElement;
  const motion = matchMedia('(prefers-reduced-motion: no-preference)');
  if (!ctx || !window.ResizeObserver || !window.IntersectionObserver) return;

  const palette = getComputedStyle(canvas);
  const colors = ['--accent', '--cyan', '--lilac', '--lime', '--purple']
    .map(name => palette.getPropertyValue(name).trim());
  const sparks = [];
  let visible = false, frame = 0, last = null, target = null;

  function reset() {
    cancelAnimationFrame(frame);
    frame = 0;
    sparks.length = 0;
    target = last = null;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
  }

  new ResizeObserver(([entry]) => {
    reset();
    const { width, height } = entry.contentRect;
    const scale = Math.min(1.5, window.devicePixelRatio || 1);
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(height * scale);
    ctx.setTransform(scale, 0, 0, scale, 0, 0);
  }).observe(canvas);

  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
    if (!visible) reset();
  }).observe(hero);
  motion.addEventListener('change', reset);
  document.addEventListener('visibilitychange', reset);

  function draw(time) {
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    if (target) {
      const from = last || target;
      const dx = target.x - from.x, dy = target.y - from.y;
      const count = Math.min(22, 5 + Math.floor(Math.hypot(dx, dy) / 4));
      for (let i = 0; i < count; i++) {
        const t = (i + Math.random()) / count;
        sparks.push({
          x: from.x + dx * t, y: from.y + dy * t,
          angle: Math.random() * Math.PI * 2,
          reach: 18 + Math.random() * 84,
          born: time, life: 420 + Math.random() * 560,
          color: colors[i % colors.length], size: 1 + Math.random() * 2
        });
      }
      if (sparks.length > 380) sparks.splice(0, sparks.length - 380);
      last = target;
      target = null;
    }
    for (let i = sparks.length - 1; i >= 0; i--) {
      const p = sparks[i];
      const age = (time - p.born) / p.life;
      if (age >= 1) { sparks.splice(i, 1); continue; }
      const angle = p.angle + age * 1.75;
      const radius = p.reach * (1 - (1 - age) ** 3) + 4;
      ctx.fillStyle = p.color;
      ctx.globalAlpha = .9 * (1 - age) ** 2;
      ctx.fillRect(p.x + radius * Math.cos(angle), p.y + radius * Math.sin(angle), p.size, p.size);
    }
    frame = sparks.length ? requestAnimationFrame(draw) : 0;
    if (!frame) last = null;
  }

  function follow(event) {
    if (!visible || !motion.matches || !event.isPrimary) return;
    const box = canvas.getBoundingClientRect();
    target = { x: event.clientX - box.left, y: event.clientY - box.top };
    if (!frame) frame = requestAnimationFrame(draw);
  }
  for (const type of ['pointermove', 'pointerdown']) {
    hero.addEventListener(type, follow, { passive: true });
  }
  hero.addEventListener('pointerleave', () => { last = null; });
})();
