(() => {
  const $ = selector => document.querySelector(selector);
  const motion = matchMedia('(prefers-reduced-motion: no-preference)');
  const animate = (element, frames) => {
    if (motion.matches && element.animate) element.animate(frames, { duration: 320, easing: 'ease-out' });
  };

  const hero = $('.intro');
  if (hero) {
    const picture = $('.portrait img');
    const clock = new Intl.DateTimeFormat('en-GB', { timeZone: 'Asia/Jakarta', hour: '2-digit', minute: '2-digit' });
    const update = () => { $('.locator time').textContent = clock.format(new Date()); };
    update();
    setInterval(update, 60000);

    hero.addEventListener('pointermove', e => {
      if (!motion.matches || e.pointerType !== 'mouse') return;
      const rect = hero.getBoundingClientRect();
      const x = (e.clientX - rect.left) / rect.width - .5;
      const y = (e.clientY - rect.top) / rect.height;
      picture.style.transform = 'translate(' + x * 19 + 'px,' + y * 7 + 'px) scale(1.015)';
    });
    const resetImage = () => { picture.style.transform = ''; };
    hero.addEventListener('pointerleave', resetImage);
    motion.addEventListener('change', resetImage);

    const filters = $('.filters');
    filters.hidden = false;
    const projects = [...document.querySelectorAll('[data-stack]')];
    const count = $('.section-head span');
    count.removeAttribute('aria-hidden');
    count.setAttribute('role', 'status');
    for (const button of filters.querySelectorAll('button')) {
      button.onclick = () => {
        filters.querySelector('[aria-pressed=true]').setAttribute('aria-pressed', 'false');
        button.setAttribute('aria-pressed', 'true');
        const filter = button.dataset.filter;
        let total = 0;
        for (const card of projects) {
          card.hidden = !!filter && !card.dataset.stack.split(',').includes(filter);
          if (!card.hidden) {
            total++;
            animate(card, [{opacity:.4, transform:'translateY(12px)'}, {opacity:1,transform:'none'}]);
          }
        }
        $('.cards').hidden = !$('.cards article:not([hidden])');
        count.textContent = '[ ' + String(total).padStart(2, '0') + ' ]';
      };
    }
  }

  const dialog = $('.viewer');
  if (!dialog?.showModal) return;
  let group, index, start;
  const display = step => {
    index = (index + step + group.length) % group.length;
    const link = group[index];
    const image = new Image();
    image.alt = link.querySelector('img').alt;
    image.src = link.href;
    $('.slide').replaceChildren(image);
    $('.viewer figcaption').textContent = link.closest('figure').querySelector('figcaption').textContent;
    $('.viewer-tools span').textContent = (index + 1) + ' / ' + group.length;
    $('.viewer-tools a').href = link.href;
    animate(image, [{opacity:.4,transform:'translateX('+ step * 14 +'px)'},{opacity:1,transform:'none'}]);
  };
  document.querySelectorAll('a.device').forEach(link => {
    link.addEventListener('click', e => {
      if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
      e.preventDefault();
      group = [...link.closest('article').querySelectorAll('a.device')];
      index = group.indexOf(link);
      display(0);
      dialog.showModal();
    });
  });
  $('.viewer-tools button').onclick = () => dialog.close();
  dialog.querySelectorAll('[data-step]').forEach(btn => btn.onclick = () => display(Number(btn.dataset.step)));
  dialog.addEventListener('keydown', e => {
    if (e.key === 'ArrowLeft') display(-1);
    if (e.key === 'ArrowRight') display(1);
  });
  const slide = $('.slide');
  slide.onpointerdown = e => {
    if (!e.isPrimary) return;
    start = e.clientX;
    slide.setPointerCapture(e.pointerId);
  };
  slide.onpointerup = e => {
    if (e.isPrimary && Math.abs(start - e.clientX) > 55) display(start > e.clientX ? 1 : -1);
    start = undefined;
  };
  slide.onpointercancel = () => { start = undefined; };
})();

