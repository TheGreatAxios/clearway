// Browser-agnostic Clearway IR snapshot collector with zero runtime dependencies.
// Licensed under the MIT OR Apache-2.0 license.

((globalScope, factory) => {
  const exportsObj = factory();
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = exportsObj;
  } else if (globalScope) {
    globalScope.collectClearwayDocument = exportsObj.collectClearwayDocument;
  }
})(
  typeof globalThis !== 'undefined' ? globalThis : typeof window !== 'undefined' ? window : null,
  () => {
    'use strict';

    const FOCUSABLE_SELECTOR = [
      'a[href]:not([tabindex="-1"])',
      'area[href]:not([tabindex="-1"])',
      'button:not([disabled]):not([tabindex="-1"])',
      'input:not([disabled]):not([type="hidden"]):not([tabindex="-1"])',
      'select:not([disabled]):not([tabindex="-1"])',
      'textarea:not([disabled]):not([tabindex="-1"])',
      'summary:not([tabindex="-1"])',
      'iframe:not([tabindex="-1"])',
      '[tabindex]:not([tabindex="-1"])',
      '[contenteditable]:not([contenteditable="false"]):not([tabindex="-1"])',
    ].join(',');

    const SKIP_CHILDREN_TAGS = new Set(['script', 'template', 'noscript']);
    const GRAPHIC_BACKDROP_TAGS = new Set(['img', 'picture', 'svg', 'video', 'canvas']);
    const SVG_NAMESPACE = 'http://www.w3.org/2000/svg';
    const PSEUDO_ELEMENTS = ['::before', '::after'];
    const TRANSPARENT_WHITE = Object.freeze({ r: 255, g: 255, b: 255, a: 1 });
    const MAX_COLOR_CACHE_SIZE = 4096;
    const COLOR_CACHE = new Map();

    let colorCanvasCtx = null;
    let colorCanvasUnavailable = false;

    const clamp = (value, min, max) => Math.max(min, Math.min(max, value));
    const finiteNumber = (v) => (typeof v === 'number' && Number.isFinite(v) ? v : null);

    function parseAlpha(rawAlpha) {
      if (rawAlpha === undefined) return 1;
      if (rawAlpha.toLowerCase() === 'none') return 0;
      const parsed = rawAlpha.endsWith('%') ? parseFloat(rawAlpha) / 100 : parseFloat(rawAlpha);
      return Number.isFinite(parsed) ? clamp(parsed, 0, 1) : 1;
    }

    function parseColorViaCanvas(value) {
      if (colorCanvasUnavailable) return null;
      try {
        if (!colorCanvasCtx) {
          if (typeof document === 'undefined' || typeof document.createElement !== 'function') {
            colorCanvasUnavailable = true;
            return null;
          }
          const canvas = document.createElement('canvas');
          canvas.width = 1;
          canvas.height = 1;
          colorCanvasCtx = canvas.getContext('2d', { willReadFrequently: true });
          if (!colorCanvasCtx) {
            colorCanvasUnavailable = true;
            return null;
          }
        }
        colorCanvasCtx.fillStyle = '#000000';
        colorCanvasCtx.fillStyle = value;
        if (colorCanvasCtx.fillStyle === '#000000') {
          colorCanvasCtx.fillStyle = '#ffffff';
          colorCanvasCtx.fillStyle = value;
          if (colorCanvasCtx.fillStyle === '#ffffff') return null;
        }
        colorCanvasCtx.clearRect(0, 0, 1, 1);
        colorCanvasCtx.fillRect(0, 0, 1, 1);
        const d = colorCanvasCtx.getImageData(0, 0, 1, 1).data;
        return { r: d[0], g: d[1], b: d[2], a: d[3] / 255 };
      } catch {
        return null;
      }
    }

    function parseRgbaUncached(value) {
      const trimmed = value.trim();
      if (!trimmed) return null;
      if (trimmed === 'transparent') return { r: 0, g: 0, b: 0, a: 0 };
      const rgb = trimmed.match(
        /^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)(?:\s*[,/]\s*([\d.]+%?))?\s*\)$/i,
      );
      if (rgb) {
        return {
          r: clamp(Math.round(parseFloat(rgb[1])), 0, 255),
          g: clamp(Math.round(parseFloat(rgb[2])), 0, 255),
          b: clamp(Math.round(parseFloat(rgb[3])), 0, 255),
          a: parseAlpha(rgb[4]),
        };
      }
      return parseColorViaCanvas(trimmed);
    }

    function parseRgba(value) {
      if (!value || typeof value !== 'string') return null;
      if (COLOR_CACHE.has(value)) return COLOR_CACHE.get(value);
      const parsed = parseRgbaUncached(value);
      const cached = parsed ? Object.freeze(parsed) : null;
      if (COLOR_CACHE.size >= MAX_COLOR_CACHE_SIZE) COLOR_CACHE.clear();
      COLOR_CACHE.set(value, cached);
      return cached;
    }

    function parseFontWeight(value) {
      if (!value) return null;
      if (value === 'normal') return 400;
      if (value === 'bold') return 700;
      const parsed = parseInt(value, 10);
      return Number.isFinite(parsed) && parsed >= 0 && parsed <= 65535 ? parsed : null;
    }

    function isHairlineBackgroundSize(bgSize) {
      if (!bgSize) return false;
      const layers = bgSize.split(',');
      for (let i = 0; i < layers.length; i++) {
        const tokens = layers[i].trim().split(/\s+/);
        let hairline = false;
        for (let j = 0; j < tokens.length; j++) {
          const tok = tokens[j].toLowerCase();
          if (tok === '0' || tok === '0%') {
            hairline = true;
            break;
          }
          const px = tok.match(/^(\d+(?:\.\d+)?|\.\d+)px$/);
          if (px && parseFloat(px[1]) <= 4) {
            hairline = true;
            break;
          }
        }
        if (!hairline) return false;
      }
      return layers.length > 0;
    }

    function parseBackgroundImage(bgImage, bgSize) {
      if (!bgImage || bgImage === 'none') {
        return { has_background_image: false, background_gradient_stops: [] };
      }
      if (/url\(/i.test(bgImage)) {
        return { has_background_image: true, background_gradient_stops: [] };
      }
      if (isHairlineBackgroundSize(bgSize)) {
        return { has_background_image: false, background_gradient_stops: [] };
      }
      const matches = bgImage.match(
        /rgba?\([^)]+\)|(?:oklab|oklch|lab|lch|hwb|hsla?|color)\([^)]+\)/gi,
      );
      const stops = [];
      if (matches) {
        for (let i = 0; i < matches.length; i++) {
          const parsed = parseRgba(matches[i]);
          if (parsed) stops.push(parsed);
        }
      }
      if (stops.length >= 2) {
        return { has_background_image: false, background_gradient_stops: stops };
      }
      return { has_background_image: true, background_gradient_stops: [] };
    }

    function isVisuallyClipped(cs) {
      const clip = (cs.clip || '').trim().toLowerCase();
      if (clip && clip !== 'auto') {
        const m = clip.match(/^rect\(\s*([^,]+)[,\s]+([^,]+)[,\s]+([^,]+)[,\s]+([^)]+)\)$/);
        if (m) {
          const [top, right, bottom, left] = [m[1], m[2], m[3], m[4]].map(parseFloat);
          if (
            Number.isFinite(top) &&
            Number.isFinite(right) &&
            Number.isFinite(bottom) &&
            Number.isFinite(left) &&
            (right <= left || bottom <= top)
          ) {
            return true;
          }
        }
      }
      const clipPath = (cs.clipPath || '').trim().toLowerCase();
      return Boolean(clipPath && clipPath !== 'none' && /^inset\(\s*50%/i.test(clipPath));
    }

    function readComputed(el, fallbackWin) {
      const elWin = (el && el.ownerDocument && el.ownerDocument.defaultView) || fallbackWin;
      if (!elWin || typeof elWin.getComputedStyle !== 'function') return null;
      const cs = elWin.getComputedStyle(el);
      const out = {};

      const color = parseRgba(cs.color);
      if (color !== null) out.color = color;
      const bgColor = parseRgba(cs.backgroundColor);
      if (bgColor !== null) out.background_color = bgColor;
      const fontSize = parseFloat(cs.fontSize);
      if (Number.isFinite(fontSize)) out.font_size_px = fontSize;
      const fontWeight = parseFontWeight(cs.fontWeight);
      if (fontWeight !== null) out.font_weight = fontWeight;
      if (cs.display) out.display = cs.display;
      if (cs.visibility) out.visibility = cs.visibility;
      const opacity = parseFloat(cs.opacity);
      if (Number.isFinite(opacity)) out.opacity = opacity;
      if (cs.textDecorationLine) out.text_decoration_line = cs.textDecorationLine;
      if (cs.fontStyle) out.font_style = cs.fontStyle;
      if (cs.overflowX) out.overflow_x = cs.overflowX;
      if (cs.overflowY) out.overflow_y = cs.overflowY;

      const scrollWidth = finiteNumber(el.scrollWidth);
      if (scrollWidth !== null) out.scroll_width = scrollWidth;
      const clientWidth = finiteNumber(el.clientWidth);
      if (clientWidth !== null) out.client_width = clientWidth;
      const scrollHeight = finiteNumber(el.scrollHeight);
      if (scrollHeight !== null) out.scroll_height = scrollHeight;
      const clientHeight = finiteNumber(el.clientHeight);
      if (clientHeight !== null) out.client_height = clientHeight;

      if (cs.textShadow && cs.textShadow !== 'none') out.has_text_shadow = true;
      const borderBottomWidth = parseFloat(cs.borderBottomWidth);
      const borderBottomColor = parseRgba(cs.borderBottomColor);
      if (
        cs.borderBottomStyle &&
        cs.borderBottomStyle !== 'none' &&
        cs.borderBottomStyle !== 'hidden' &&
        Number.isFinite(borderBottomWidth) &&
        borderBottomWidth > 0 &&
        (!borderBottomColor || borderBottomColor.a > 0)
      ) {
        out.has_border_bottom = true;
      }
      if (cs.boxShadow && cs.boxShadow !== 'none') out.has_box_shadow = true;

      const bgClip = (cs.backgroundClip || cs.webkitBackgroundClip || '').trim().toLowerCase();
      if (bgClip === 'text' || bgClip.split(',').some((p) => p.trim() === 'text')) {
        out.has_background_image = true;
      } else {
        const bgInfo = parseBackgroundImage(cs.backgroundImage, cs.backgroundSize);
        if (bgInfo.has_background_image) out.has_background_image = true;
        if (bgInfo.background_gradient_stops.length > 0) {
          out.background_gradient_stops = bgInfo.background_gradient_stops;
        }
      }
      if (cs.pointerEvents) out.pointer_events = cs.pointerEvents;
      if (isVisuallyClipped(cs)) out.is_clipped = true;
      return out;
    }

    function hasDirectText(el) {
      for (let i = 0; i < el.childNodes.length; i++) {
        const c = el.childNodes[i];
        if (c.nodeType === 3 && c.nodeValue && c.nodeValue.trim().length > 0) return true;
      }
      return false;
    }

    function compositeOver(fg, bg) {
      const fa = clamp(fg.a, 0, 1);
      const ba = clamp(bg.a, 0, 1);
      const outA = fa + ba * (1 - fa);
      if (outA <= 1e-6) return { r: 0, g: 0, b: 0, a: 0 };
      const blend = (fc, bc) => clamp(Math.round((fc * fa + bc * ba * (1 - fa)) / outA), 0, 255);
      return { r: blend(fg.r, bg.r), g: blend(fg.g, bg.g), b: blend(fg.b, bg.b), a: outA };
    }

    function hasNonHairlineBgImage(cs) {
      return Boolean(
        cs.backgroundImage &&
          cs.backgroundImage !== 'none' &&
          !(!/url\(/i.test(cs.backgroundImage) && isHairlineBackgroundSize(cs.backgroundSize)),
      );
    }

    function hasPseudoBackdrop(el, ownerWin) {
      if (!el || !ownerWin || typeof ownerWin.getComputedStyle !== 'function') return false;
      for (let i = 0; i < PSEUDO_ELEMENTS.length; i++) {
        const pcs = ownerWin.getComputedStyle(el, PSEUDO_ELEMENTS[i]);
        if (!pcs) continue;
        const content = (pcs.content || '').trim();
        if (!content || content === 'none' || content === 'normal') continue;
        if (pcs.display === 'none' || pcs.visibility === 'hidden' || pcs.visibility === 'collapse') {
          continue;
        }
        const op = parseFloat(pcs.opacity);
        if (Number.isFinite(op) && op <= 0) continue;
        const pw = parseFloat(pcs.width);
        const ph = parseFloat(pcs.height);
        if ((Number.isFinite(pw) && pw <= 4) || (Number.isFinite(ph) && ph <= 4)) continue;
        if (hasNonHairlineBgImage(pcs)) return true;
        const pbg = parseRgba(pcs.backgroundColor);
        if (pbg && pbg.a > 0) return true;
      }
      return false;
    }

    function rectContainsPoint(r, cx, cy) {
      return Boolean(
        r && r.width > 0 && r.height > 0 && cx >= r.left && cx <= r.right && cy >= r.top && cy <= r.bottom,
      );
    }

    function subtreeHasBackdropAtPoint(root, cx, cy, ownerWin) {
      const queue = [{ node: root, depth: 0 }];
      let visited = 0;
      while (queue.length > 0 && visited < 24) {
        const { node, depth } = queue.shift();
        visited++;
        const cs = ownerWin.getComputedStyle(node);
        if (cs.display === 'none' || cs.visibility === 'hidden' || cs.visibility === 'collapse') {
          continue;
        }
        const op = parseFloat(cs.opacity);
        const effOp = Number.isFinite(op) ? clamp(op, 0, 1) : 1;
        if (effOp <= 0) continue;
        const r = typeof node.getBoundingClientRect === 'function' ? node.getBoundingClientRect() : null;
        if (!rectContainsPoint(r, cx, cy)) continue;
        const tag = (node.localName || node.tagName || '').toLowerCase();
        if (GRAPHIC_BACKDROP_TAGS.has(tag) || node.namespaceURI === SVG_NAMESPACE) return true;
        if (hasNonHairlineBgImage(cs) || hasPseudoBackdrop(node, ownerWin)) return true;
        const bg = parseRgba(cs.backgroundColor);
        if (bg && bg.a * effOp > 0) return true;
        if (depth < 4 && node.children) {
          for (let i = 0; i < node.children.length; i++) {
            queue.push({ node: node.children[i], depth: depth + 1 });
          }
        }
      }
      return false;
    }

    function hasOffscreenBackdrop(el, cx, cy, ownerDoc, ownerWin) {
      let cur = el;
      let depth = 0;
      while (cur && cur.nodeType === 1 && depth < 64) {
        depth++;
        const cs = ownerWin.getComputedStyle(cur);
        const op = parseFloat(cs.opacity);
        const effOp = Number.isFinite(op) ? clamp(op, 0, 1) : 1;
        if (effOp > 0 && hasPseudoBackdrop(cur, ownerWin)) return true;
        if (cur !== el) {
          if (effOp > 0 && hasNonHairlineBgImage(cs)) return false;
          const bg = parseRgba(cs.backgroundColor);
          if (bg && bg.a * effOp >= 0.99) return false;
        }
        const parent = cur.parentElement;
        if (!parent || parent === ownerDoc.documentElement) break;
        const siblings = parent.children;
        const limit = Math.min(siblings.length, 64);
        let seenCur = false;
        for (let i = 0; i < limit; i++) {
          const sib = siblings[i];
          if (sib === cur) {
            seenCur = true;
            continue;
          }
          if (seenCur) {
            const scs = ownerWin.getComputedStyle(sib);
            const z = parseInt(scs.zIndex, 10);
            if (scs.position !== 'absolute' && scs.position !== 'fixed' && !(Number.isFinite(z) && z < 0)) {
              continue;
            }
          }
          if (subtreeHasBackdropAtPoint(sib, cx, cy, ownerWin)) return true;
        }
        cur = parent;
      }
      return false;
    }

    function populateVisualBackground(el, computed, rect, fallbackDoc, fallbackWin) {
      if (!computed || !rect || rect.width <= 0 || rect.height <= 0) return;
      if (
        computed.display === 'none' ||
        computed.visibility === 'hidden' ||
        computed.visibility === 'collapse' ||
        (computed.opacity !== undefined && computed.opacity <= 0)
      ) {
        return;
      }
      if (!hasDirectText(el)) return;
      if (
        computed.has_background_image ||
        (computed.background_gradient_stops && computed.background_gradient_stops.length > 0)
      ) {
        return;
      }
      const ownOp = computed.opacity != null ? clamp(computed.opacity, 0, 1) : 1;
      if (computed.background_color && computed.background_color.a * ownOp >= 0.99) return;

      const ownerDoc = el.ownerDocument || fallbackDoc;
      const ownerWin = (ownerDoc && ownerDoc.defaultView) || fallbackWin;
      if (!ownerDoc || typeof ownerDoc.elementsFromPoint !== 'function' || !ownerWin) return;

      const cx = rect.x + rect.width / 2;
      const cy = rect.y + rect.height / 2;
      if (cx < 0 || cx >= ownerWin.innerWidth || cy < 0 || cy >= ownerWin.innerHeight) {
        if (hasOffscreenBackdrop(el, cx, cy, ownerDoc, ownerWin)) computed.has_background_image = true;
        return;
      }

      const stack = ownerDoc.elementsFromPoint(cx, cy);
      const idx = stack.indexOf(el);
      if (idx === -1) {
        if (hasOffscreenBackdrop(el, cx, cy, ownerDoc, ownerWin)) computed.has_background_image = true;
        return;
      }
      if (hasPseudoBackdrop(el, ownerWin)) {
        computed.has_background_image = true;
        return;
      }

      const htmlEl = ownerDoc.documentElement;
      let bodyPropagatesToCanvas = false;
      if (htmlEl && ownerDoc.body) {
        const htmlCs = ownerWin.getComputedStyle(htmlEl);
        const htmlBg = parseRgba(htmlCs.backgroundColor);
        bodyPropagatesToCanvas =
          (!htmlBg || htmlBg.a === 0) && (!htmlCs.backgroundImage || htmlCs.backgroundImage === 'none');
      }

      const layers = [];
      let deferredCanvasLayer = null;
      let deferredCanvasBgImage = false;
      for (let i = idx + 1; i < stack.length; i++) {
        const layer = stack[i];
        const lcs = ownerWin.getComputedStyle(layer);
        const lop = parseFloat(lcs.opacity);
        const op = Number.isFinite(lop) ? clamp(lop, 0, 1) : 1;
        if (op <= 0) continue;
        const ltag = (layer.localName || layer.tagName || '').toLowerCase();
        if (GRAPHIC_BACKDROP_TAGS.has(ltag) || layer.namespaceURI === SVG_NAMESPACE) {
          computed.has_background_image = true;
          return;
        }
        const isPropagatedBody = bodyPropagatesToCanvas && layer === ownerDoc.body;
        if (!isPropagatedBody && hasPseudoBackdrop(layer, ownerWin)) {
          computed.has_background_image = true;
          return;
        }
        if (hasNonHairlineBgImage(lcs)) {
          if (isPropagatedBody) {
            deferredCanvasBgImage = /url\(/i.test(lcs.backgroundImage);
            continue;
          }
          if (/url\(/i.test(lcs.backgroundImage) || !layer.contains(el)) {
            computed.has_background_image = true;
          }
          return;
        }
        const lbg = parseRgba(lcs.backgroundColor);
        if (lbg && lbg.a * op > 0) {
          const effA = clamp(lbg.a * op, 0, 1);
          const entry = { r: lbg.r, g: lbg.g, b: lbg.b, a: effA };
          if (isPropagatedBody) {
            deferredCanvasLayer = entry;
            continue;
          }
          layers.push(entry);
          if (effA >= 0.99) break;
        }
      }

      const hitOpaqueLayer = layers.length > 0 && layers[layers.length - 1].a >= 0.99;
      if (!hitOpaqueLayer) {
        if (deferredCanvasBgImage) {
          computed.has_background_image = true;
          return;
        }
        if (deferredCanvasLayer) layers.push(deferredCanvasLayer);
      }

      let result = { ...TRANSPARENT_WHITE };
      for (let i = layers.length - 1; i >= 0; i--) {
        result = compositeOver(layers[i], result);
      }
      if (computed.background_color && computed.background_color.a > 0) {
        const effA = clamp(computed.background_color.a * ownOp, 0, 1);
        if (effA > 0) {
          result = compositeOver({ ...computed.background_color, a: effA }, result);
        }
      }
      computed.visual_background = result;
    }

    function readFrameHasFocusable(el, tag) {
      if (tag !== 'iframe' && tag !== 'frame') return null;
      try {
        const frameDoc = el.contentDocument;
        return frameDoc ? Boolean(frameDoc.querySelector(FOCUSABLE_SELECTOR)) : null;
      } catch {
        return null;
      }
    }

    function readRect(el) {
      if (typeof el.getBoundingClientRect !== 'function') return null;
      const r = el.getBoundingClientRect();
      return { x: r.x ?? r.left ?? 0, y: r.y ?? r.top ?? 0, width: r.width ?? 0, height: r.height ?? 0 };
    }

    function appendChild(nodes, parentId, childId) {
      const parent = nodes[parentId];
      if (parent.children) parent.children.push(childId);
      else parent.children = [childId];
    }

    function walkDomTree(domNode, parentId, state) {
      if (!domNode) return;
      if (domNode.nodeType === 9 || domNode.nodeType === 11) {
        for (let i = 0; i < domNode.childNodes.length; i++) {
          walkDomTree(domNode.childNodes[i], parentId, state);
        }
        return;
      }
      if (domNode.nodeType === 3) {
        const text = domNode.nodeValue || '';
        if (!text) return;
        const id = state.nodes.length;
        state.nodes.push({ id, parent: parentId, tag: '#text', text });
        appendChild(state.nodes, parentId, id);
        return;
      }
      if (domNode.nodeType !== 1) return;

      const attrs = {};
      let hasAttrs = false;
      for (let i = 0; i < domNode.attributes.length; i++) {
        const attr = domNode.attributes[i];
        attrs[attr.name.toLowerCase()] = attr.value;
        hasAttrs = true;
      }
      const tag = (domNode.localName || domNode.tagName || '').toLowerCase();
      const frameHasFocusable = readFrameHasFocusable(domNode, tag);
      const computed = readComputed(domNode, state.win);
      const rect = readRect(domNode);
      populateVisualBackground(domNode, computed, rect, state.doc, state.win);

      const id = state.nodes.length;
      const node = { id, parent: parentId, tag };
      if (hasAttrs) node.attrs = attrs;
      if (computed !== null) node.computed = computed;
      if (rect !== null) node.rect = rect;
      if (frameHasFocusable !== null) node.frame_has_focusable = frameHasFocusable;
      state.nodes.push(node);
      appendChild(state.nodes, parentId, id);

      if (tag === 'iframe') {
        const ariaHidden = (attrs['aria-hidden'] || '').trim().toLowerCase() === 'true';
        const selfHidden =
          'hidden' in attrs ||
          (computed &&
            (computed.display === 'none' ||
              computed.visibility === 'hidden' ||
              computed.visibility === 'collapse')) ||
          (rect && (rect.width <= 0 || rect.height <= 0));
        if (!ariaHidden && !selfHidden) {
          try {
            const frameDoc = domNode.contentDocument;
            if (frameDoc && !state.visitedDocs.has(frameDoc) && frameDoc.body) {
              state.visitedDocs.add(frameDoc);
              for (let i = 0; i < frameDoc.body.childNodes.length; i++) {
                walkDomTree(frameDoc.body.childNodes[i], id, state);
              }
            }
          } catch {
            // Cross-origin iframe.
          }
        }
      } else if (domNode.shadowRoot) {
        walkDomTree(domNode.shadowRoot, id, state);
      } else if (tag === 'slot' && typeof domNode.assignedNodes === 'function') {
        const assigned = domNode.assignedNodes({ flatten: true });
        const children = assigned.length > 0 ? assigned : domNode.childNodes;
        for (let i = 0; i < children.length; i++) {
          walkDomTree(children[i], id, state);
        }
      } else if (!SKIP_CHILDREN_TAGS.has(tag)) {
        for (let i = 0; i < domNode.childNodes.length; i++) {
          walkDomTree(domNode.childNodes[i], id, state);
        }
      }
    }

    function collectClearwayDocument(root = document) {
      const doc =
        root && root.nodeType === 9 ? root : (root && root.ownerDocument) || document;
      const win = (doc && doc.defaultView) || (typeof window !== 'undefined' ? window : null);
      const nodes = [{ id: 0, tag: '#document' }];
      const state = { nodes, visitedDocs: new Set(doc ? [doc] : []), doc, win };
      walkDomTree(root, 0, state);
      return { nodes, root: 0 };
    }

    return { collectClearwayDocument, parseRgba, parseBackgroundImage };
  },
);
