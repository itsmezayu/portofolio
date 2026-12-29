(() => {
  // Keep query strings, fragments and private routes out of public page views.
  if (document.querySelector('script[src="/_vercel/insights/script.js"]')) {
    window.vaq = window.vaq || [];
    window.vaq.push(['beforeSend', event => {
      const url = new URL(event.url, location.origin);
      if (!/^\/(?:id\/?)?(?:projects\/[a-z0-9-]+\/?)?$/.test(url.pathname)) return null;
      return { ...event, url: url.origin + url.pathname };
    }]);
  }
  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  const trayControllers = [];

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
            // Also reveal horizontal tray siblings so peeking cards are immediately visible
            const tray = entry.target.closest('[data-tray]') || (entry.target.matches('[data-tray], .feature') ? entry.target : null);
            if (tray) {
              $$('[data-reveal]', tray).forEach((child) => {
                child.setAttribute('data-reveal', 'in');
                io.unobserve(child);
              });
            }
            io.unobserve(entry.target);
          }
        }
      }, { threshold: 0.05, rootMargin: '0px 0px -24px 0px' });
      reveals.forEach(el => io.observe(el));
    }
  }

  // 3. Scrollability affordance hints fallback for browsers without scroll-driven animations
  if ('IntersectionObserver' in window && (!window.CSS?.supports || !CSS.supports('animation-timeline', 'scroll()'))) {
    $$('[data-scroll-fade]').forEach((scroller) => {
      const start = document.createElement('span');
      const end = document.createElement('span');
      for (const sentinel of [start, end]) {
        sentinel.setAttribute('aria-hidden', 'true');
        sentinel.style.cssText = 'flex: 0 0 1px; min-inline-size: 1px; min-block-size: 1px; pointer-events: none;';
      }
      scroller.prepend(start);
      scroller.append(end);
      const obs = new IntersectionObserver((entries) => {
        for (const entry of entries) {
          scroller.classList.toggle(entry.target === start ? 'more-start' : 'more-end', !entry.isIntersecting);
        }
      }, { root: scroller, rootMargin: '1px' });
      obs.observe(start);
      obs.observe(end);
    });
  }

  // 4. Mobile scroll-snap carousel / tray controller (featured screens + secondary project cards)
  $$('[data-tray]').forEach((tray) => {
    const track = $('[data-tray-track]', tray);
    const bar = $('.tray-bar', tray);
    const markersNav = $('.tray-markers', tray);
    const prevBtn = $('[data-dir="-1"]', tray);
    const nextBtn = $('[data-dir="1"]', tray);
    const statusEl = $('.tray-status', tray);
    if (!track || !bar || !markersNav) return;

    const ofWord = tray.dataset.of || 'of';
    let slides = [];
    let markers = [];
    let activeIdx = 0;
    let settledIdx = 0;
    let pendingTarget = null;
    let rafId = 0;
    let debounceId = 0;

    const isHorizontalTray = () => {
      if (slides.length <= 1) return false;
      const style = getComputedStyle(track);
      return style.overflowX === 'auto' || style.overflowX === 'scroll';
    };

    const slideCenterOffset = (slide) => {
      const trackRect = track.getBoundingClientRect();
      const slideRect = slide.getBoundingClientRect();
      const alignStart = getComputedStyle(slide).scrollSnapAlign.includes('start');
      if (alignStart) {
        const padLeft = parseFloat(getComputedStyle(track).scrollPaddingLeft) || 0;
        return (slideRect.left - trackRect.left) - padLeft;
      }
      return (slideRect.left + slideRect.width / 2) - (trackRect.left + trackRect.width / 2);
    };

    const findNearestIndex = () => {
      if (!slides.length) return 0;
      let best = 0;
      let bestDist = Infinity;
      slides.forEach((slide, idx) => {
        const dist = Math.abs(slideCenterOffset(slide));
        if (dist < bestDist) {
          bestDist = dist;
          best = idx;
        }
      });
      return best;
    };

    const paintActiveMarker = (idx) => {
      if (idx === activeIdx && markers[idx]?.getAttribute('aria-current') === 'true') return;
      activeIdx = idx;
      markers.forEach((btn, i) => {
        if (i === idx) btn.setAttribute('aria-current', 'true');
        else btn.removeAttribute('aria-current');
      });
    };

    const syncButtons = (idx) => {
      if (!prevBtn || !nextBtn) return;
      const atStart = idx <= 0;
      const atEnd = idx >= slides.length - 1;
      if (atStart && document.activeElement === prevBtn) nextBtn.focus();
      if (atEnd && document.activeElement === nextBtn) prevBtn.focus();
      prevBtn.disabled = atStart;
      nextBtn.disabled = atEnd;
    };

    const scrollToSlide = (targetIdx) => {
      const clamped = Math.max(0, Math.min(slides.length - 1, targetIdx));
      const slide = slides[clamped];
      if (!slide) return;
      pendingTarget = clamped;
      paintActiveMarker(clamped);
      syncButtons(clamped);
      const delta = slideCenterOffset(slide);
      track.scrollBy({
        left: delta,
        behavior: reducedMotion.matches ? 'instant' : 'smooth',
      });
    };

    const onSettle = (announce = true) => {
      pendingTarget = null;
      if (!isHorizontalTray()) return;
      const idx = findNearestIndex();
      paintActiveMarker(idx);
      syncButtons(idx);
      if (announce && idx !== settledIdx && statusEl) {
        const name = slides[idx]?.dataset.markerName || '';
        statusEl.textContent = `${idx + 1} ${ofWord} ${slides.length}${name ? ': ' + name : ''}`;
      }
      settledIdx = idx;
    };

    const rebuild = () => {
      slides = [...track.children].filter(el => !el.hidden && el.matches('article, figure'));
      const active = isHorizontalTray();
      bar.hidden = !active;
      if (active) {
        track.setAttribute('tabindex', '0');
      } else {
        track.removeAttribute('tabindex');
        return;
      }

      markersNav.replaceChildren();
      markers = slides.map((slide, idx) => {
        const btn = document.createElement('button');
        btn.type = 'button';
        const label = slide.dataset.markerName || `${idx + 1}`;
        btn.setAttribute('aria-label', `${idx + 1} ${ofWord} ${slides.length}: ${label}`);
        btn.onclick = () => scrollToSlide(idx);
        markersNav.append(btn);
        return btn;
      });

      activeIdx = -1;
      const current = findNearestIndex();
      settledIdx = current;
      paintActiveMarker(current);
      syncButtons(current);
    };

    prevBtn?.addEventListener('click', () => {
      const base = pendingTarget !== null ? pendingTarget : findNearestIndex();
      scrollToSlide(base - 1);
    });
    nextBtn?.addEventListener('click', () => {
      const base = pendingTarget !== null ? pendingTarget : findNearestIndex();
      scrollToSlide(base + 1);
    });

    track.addEventListener('scroll', () => {
      if (pendingTarget === null && !rafId) {
        rafId = requestAnimationFrame(() => {
          rafId = 0;
          if (isHorizontalTray()) paintActiveMarker(findNearestIndex());
        });
      }
      if (!('onscrollend' in window)) {
        clearTimeout(debounceId);
        debounceId = setTimeout(() => onSettle(true), 130);
      }
    }, { passive: true });

    if ('onscrollend' in window) {
      track.addEventListener('scrollend', () => onSettle(true), { passive: true });
    }

    if ('ResizeObserver' in window) {
      new ResizeObserver(() => rebuild()).observe(track);
    } else {
      window.addEventListener('resize', rebuild, { passive: true });
    }

    rebuild();
    trayControllers.push({ tray, track, rebuild });
  });

  // 5. Live Surabaya clock + subtle pointer parallax on hero portrait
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

  // 6. Tech stack filter with horizontal chip centering & tray sync
  const filters = $('.filters');
  if (filters) {
    filters.hidden = false;
    const items = $$('[data-stack]');
    const countEl = $('.project-count');
    const cardsTray = $('.cards-tray');
    const cardsGrid = $('.cards');
    const featuredList = $('.featured-list');

    filters.addEventListener('click', (e) => {
      const btn = e.target.closest('button[data-filter]');
      if (!btn) return;
      const active = filters.querySelector('[aria-pressed="true"]');
      if (active) active.setAttribute('aria-pressed', 'false');
      btn.setAttribute('aria-pressed', 'true');

      // Smoothly center tapped filter chip inside horizontal tray without scrolling the page
      if (filters.scrollWidth > filters.clientWidth) {
        const fRect = filters.getBoundingClientRect();
        const bRect = btn.getBoundingClientRect();
        const offset = (bRect.left + bRect.width / 2) - (fRect.left + fRect.width / 2);
        filters.scrollBy({
          left: offset,
          behavior: reducedMotion.matches ? 'instant' : 'smooth',
        });
      }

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
              { duration: 340, delay: Math.min(i * 35, 140), easing: 'cubic-bezier(.22, 1, .36, 1)' }
            );
          }
        }
      });

      const hasVisibleCards = Boolean(cardsGrid?.querySelector('article:not([hidden])'));
      if (cardsTray) cardsTray.hidden = !hasVisibleCards;
      else if (cardsGrid) cardsGrid.hidden = !hasVisibleCards;
      if (featuredList) featuredList.hidden = !featuredList.querySelector('article:not([hidden])');
      if (countEl) countEl.textContent = `[ ${String(visibleCount).padStart(2, '0')} ]`;

      if (cardsGrid) cardsGrid.scrollTo({ left: 0, behavior: 'instant' });
      trayControllers.forEach(ctrl => ctrl.rebuild());
    });
  }

  // 7. One-click copy email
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

  // 8. Direct Supabase contact form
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

  // 9. Lightbox gallery viewer for project screens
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
    $('.viewer-counter', dialog).textContent = `${index + 1} / ${group.length}`;
    $('.viewer-open', dialog).href = link.href;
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
  // Safari fallback for declarative light-dismiss (closedby="any")
  if (!('closedBy' in HTMLDialogElement.prototype)) {
    const outside = (e) => {
      const r = dialog.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    };
    let pressedOutside = false;
    dialog.addEventListener('pointerdown', (e) => { pressedOutside = outside(e); });
    dialog.addEventListener('pointerup', (e) => { if (pressedOutside && outside(e)) dialog.close(); });
  }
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
