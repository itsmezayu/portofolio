(() => {
  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');

  // 1. Sticky header state + GPU scroll progress bar
  const header = $('#site-header');
  const progress = $('.scroll-progress');
  if (header && progress) {
    let ticking = false;
    const syncScroll = () => {
      const y = window.scrollY || 0;
      header.classList.toggle('is-scrolled', y > 24);
      const max = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
      progress.style.transform = `scaleX(${Math.min(1, Math.max(0, y / max))})`;
      ticking = false;
    };
    syncScroll();
    window.addEventListener('scroll', () => {
      if (!ticking) {
        ticking = true;
        requestAnimationFrame(syncScroll);
      }
    }, { passive: true });
    window.addEventListener('resize', syncScroll, { passive: true });
  }

  // 2. Smooth scroll-triggered reveals via IntersectionObserver (runs once per element)
  const reveals = $$('[data-reveal]');
  if (reveals.length) {
    if (reducedMotion.matches || !('IntersectionObserver' in window)) {
      reveals.forEach(el => el.setAttribute('data-reveal', 'in'));
    } else {
      const io = new IntersectionObserver((entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            entry.target.setAttribute('data-reveal', 'in');
            io.unobserve(entry.target);
          }
        }
      }, { threshold: 0.1, rootMargin: '0px 0px -36px 0px' });
      reveals.forEach(el => io.observe(el));
    }
  }

  // 3. Live Surabaya clock + subtle pointer parallax on hero portrait
  const hero = $('.intro');
  if (hero) {
    const locator = $('.locator');
    const timeEl = $('.locator time');
    if (locator && timeEl) {
      const tz = locator.dataset.tz || 'Asia/Jakarta';
      const fmt = new Intl.DateTimeFormat('en-GB', {
        timeZone: tz,
        hour: '2-digit',
        minute: '2-digit',
      });
      const updateClock = () => { timeEl.textContent = fmt.format(new Date()); };
      updateClock();
      setInterval(updateClock, 30000);
    }

    const portraitImg = $('.portrait img');
    if (portraitImg) {
      hero.addEventListener('pointermove', (e) => {
        if (reducedMotion.matches || e.pointerType !== 'mouse') return;
        const rect = hero.getBoundingClientRect();
        const x = (e.clientX - rect.left) / rect.width - 0.5;
        const y = (e.clientY - rect.top) / rect.height - 0.5;
        portraitImg.style.transform = `translate3d(${(x * 16).toFixed(1)}px, ${(y * 10).toFixed(1)}px, 0) scale(1.015)`;
      }, { passive: true });
      const resetPortrait = () => { portraitImg.style.transform = ''; };
      hero.addEventListener('pointerleave', resetPortrait);
      reducedMotion.addEventListener('change', resetPortrait);
    }
  }

  // 4. Tech stack filter with smooth entrance
  const filters = $('.filters');
  if (filters) {
    filters.hidden = false;
    const items = $$('[data-stack]');
    const countEl = $('.project-count');
    const cardsGrid = $('.cards');
    const featuredList = $('.featured-list');

    filters.addEventListener('click', (e) => {
      const btn = e.target.closest('button[data-filter]');
      if (!btn) return;
      const active = filters.querySelector('[aria-pressed="true"]');
      if (active) active.setAttribute('aria-pressed', 'false');
      btn.setAttribute('aria-pressed', 'true');

      const tag = btn.dataset.filter;
      let visibleCount = 0;
      items.forEach((item, i) => {
        const stacks = (item.dataset.stack || '').split(',').map(s => s.trim());
        const show = !tag || stacks.includes(tag);
        item.hidden = !show;
        if (show) {
          visibleCount++;
          item.setAttribute('data-reveal', 'in');
          if (!reducedMotion.matches && item.animate) {
            item.animate(
              [
                { opacity: 0.25, transform: 'translateY(14px)' },
                { opacity: 1, transform: 'none' },
              ],
              { duration: 360, delay: Math.min(i * 35, 160), easing: 'cubic-bezier(.22, 1, .36, 1)' }
            );
          }
        }
      });

      if (cardsGrid) cardsGrid.hidden = !cardsGrid.querySelector('article:not([hidden])');
      if (featuredList) featuredList.hidden = !featuredList.querySelector('article:not([hidden])');
      if (countEl) countEl.textContent = `[ ${String(visibleCount).padStart(2, '0')} ]`;
    });
  }

  // 5. One-click copy email
  const copyBtn = $('.copy-btn');
  if (copyBtn) {
    copyBtn.addEventListener('click', async () => {
      const value = copyBtn.dataset.copy;
      try {
        await navigator.clipboard.writeText(value);
        copyBtn.textContent = copyBtn.dataset.done || 'Copied';
        copyBtn.dataset.copied = 'true';
        setTimeout(() => {
          copyBtn.textContent = copyBtn.dataset.label || 'Copy';
          delete copyBtn.dataset.copied;
        }, 2000);
      } catch {
        location.href = `mailto:${value}`;
      }
    });
  }

  // 6. Direct Supabase contact form
  const contactForm = $('#contact-form');
  const contactStatus = $('#contact-status');
  if (contactForm && contactStatus) {
    contactForm.addEventListener('submit', async (e) => {
      e.preventDefault();
      const submitBtn = contactForm.querySelector('button[type="submit"]');
      const labelSpan = submitBtn.querySelector('span');
      const originalLabel = labelSpan.textContent;
      const fd = new FormData(contactForm);

      submitBtn.disabled = true;
      labelSpan.textContent = contactForm.dataset.sending || 'Sending...';
      contactStatus.textContent = '';
      delete contactStatus.dataset.error;

      try {
        const res = await fetch('/api/contact', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            name: String(fd.get('name') || ''),
            email: String(fd.get('email') || ''),
            topic: String(fd.get('topic') || ''),
            message: String(fd.get('message') || ''),
            website: String(fd.get('website') || ''),
          }),
        });
        if (!res.ok) {
          const text = await res.text();
          throw new Error(text.slice(0, 180) || contactForm.dataset.error);
        }
        contactForm.reset();
        contactStatus.textContent = contactForm.dataset.success || 'Message delivered.';
      } catch (err) {
        contactStatus.textContent = err.message || contactForm.dataset.error;
        contactStatus.dataset.error = 'true';
      } finally {
        submitBtn.disabled = false;
        labelSpan.textContent = originalLabel;
      }
    });
  }

  // 7. Lightbox gallery viewer for project screens
  const dialog = $('.viewer');
  if (!dialog?.showModal) return;
  let group = [];
  let index = 0;
  let dragStart;

  const showSlide = (step) => {
    index = (index + step + group.length) % group.length;
    const link = group[index];
    const img = new Image();
    img.alt = link.querySelector('img')?.alt || '';
    img.src = link.href;
    $('.slide', dialog).replaceChildren(img);
    const figCap = link.dataset.caption || link.closest('figure')?.querySelector('figcaption')?.textContent || '';
    $('figcaption', dialog).textContent = figCap;
    $('.viewer-tools span', dialog).textContent = `${index + 1} / ${group.length}`;
    $('.viewer-tools a', dialog).href = link.href;
    if (!reducedMotion.matches && img.animate) {
      img.animate(
        [
          { opacity: 0.35, transform: `translateX(${step * 18}px)` },
          { opacity: 1, transform: 'none' },
        ],
        { duration: 280, easing: 'cubic-bezier(.22, 1, .36, 1)' }
      );
    }
  };

  $$('a.device').forEach((link) => {
    link.addEventListener('click', (e) => {
      if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
      e.preventDefault();
      const container = link.closest('article') || document;
      group = $$('a.device', container);
      index = Math.max(0, group.indexOf(link));
      showSlide(0);
      dialog.showModal();
    });
  });

  $('.viewer-close', dialog).onclick = () => dialog.close();
  $$('[data-step]', dialog).forEach((btn) => {
    btn.onclick = () => showSlide(Number(btn.dataset.step));
  });
  dialog.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowLeft') showSlide(-1);
    if (e.key === 'ArrowRight') showSlide(1);
  });
  const slide = $('.slide', dialog);
  slide.onpointerdown = (e) => {
    if (!e.isPrimary) return;
    dragStart = e.clientX;
    slide.setPointerCapture(e.pointerId);
  };
  slide.onpointerup = (e) => {
    if (e.isPrimary && dragStart !== undefined && Math.abs(dragStart - e.clientX) > 50) {
      showSlide(dragStart > e.clientX ? 1 : -1);
    }
    dragStart = undefined;
  };
  slide.onpointercancel = () => { dragStart = undefined; };
})();
