/* <mathix-tikz> et montage automatique dans une page. */
import { Figure } from './figure.js';

export function definisElement(nom = 'mathix-tikz') {
  if (typeof customElements === 'undefined' || customElements.get(nom)) return;
  customElements.define(nom, class extends HTMLElement {
    static get observedAttributes() { return ['code', 'theme']; }
    connectedCallback() {
      if (this.figure) return;
      queueMicrotask(() => {
        if (this.figure || !this.isConnected) return;
        const s = this.querySelector('script[type="text/tikz"],template'); this._c = this._c ?? this.getAttribute('code') ?? (s ? (s.content || s).textContent : this.textContent);
        this.textContent = ''; this.style.display = 'block';
        this.figure = new Figure(this, { code: this._c, fixe: this.hasAttribute('fixe'), theme: this.getAttribute('theme') || 'auto', hauteurMax: +this.getAttribute('hauteur') || 460, commandes: this.getAttribute('commandes') !== 'non' });
        for (const t of ['change', 'mission', 'fin', 'erreur']) this.figure.sur(t, x => this.dispatchEvent(new CustomEvent('tikz-' + t, { detail: x, bubbles: true })));
      });
    }
    disconnectedCallback() { queueMicrotask(() => { if (!this.isConnected && this.figure) { this.figure.detruit(); this.figure = null; } }); }
    attributeChangedCallback(n, a, b) { if (a === b || !this.figure) return; if (n === 'code') { this._c = b; this.figure.remplace(b || ''); } else this.figure.theme(b || 'auto'); }
    get code() { return this._c; }
    set code(c) { this._c = c; if (this.figure) this.figure.remplace(c); }
  });
}
/** Remplace les blocs TikZ d'une page (Markdown compris) par des figures vivantes. */
export function monteTout(racine = document, options = {}) {
  return [...racine.querySelectorAll('script[type="text/tikz"]:not([data-mt]),pre>code.language-tikz:not([data-mt])')].filter(s => !s.closest('mathix-tikz')).map(s => {
    s.dataset.mt = '1'; const c = s.textContent, cible = s.tagName === 'CODE' ? s.parentElement : s, d = document.createElement('div'); d.className = 'mt-hote'; cible.parentNode.insertBefore(d, cible); cible.style.display = 'none'; return new Figure(d, { ...options, code: c });
  });
}
