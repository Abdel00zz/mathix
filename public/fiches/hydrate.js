(function () {
  'use strict';
  var MACROS = {"\\Bin":"\\mathcal{B}\\left( #1, #2 \\right)","\\C":"\\mathbb{C}","\\Cov":"\\text{Cov}\\left( #1 \\right)","\\Cstar":"\\mathbb{C}^*","\\D":"\\mathbb{D}","\\De":"\\Delta","\\Esper":"\\mathbb{E}\\left[ #1 \\right]","\\FI":"\\left[#1\\right]_{#2}^{#3}","\\Ga":"\\Gamma","\\K":"\\mathbb{K}","\\La":"\\Lambda","\\N":"\\mathbb{N}","\\Norm":"\\mathcal{N}\\left( #1, #2 \\right)","\\Nstar":"\\mathbb{N}^*","\\Oij":"(O\\,; \\overrightarrow{i}\\,, \\overrightarrow{j})","\\Oijk":"(O\\,; \\overrightarrow{i}\\,, \\overrightarrow{j}\\,, \\overrightarrow{k})","\\Om":"\\Omega","\\Primes":"\\mathbb{P}","\\Proba":"\\mathbb{P}\\left( #1 \\right)","\\ProbaC":"\\mathbb{P}_{#1}\\left( #2 \\right)","\\Q":"\\mathbb{Q}","\\Qstar":"\\mathbb{Q}^*","\\R":"\\mathbb{R}","\\Rminus":"\\mathbb{R}_-","\\Rplus":"\\mathbb{R}_+","\\Rplusstar":"\\mathbb{R}_+^*","\\Rstar":"\\mathbb{R}^*","\\Si":"\\Sigma","\\Th":"\\Theta","\\Var":"\\mathbb{V}\\left( #1 \\right)","\\Z":"\\mathbb{Z}","\\Zstar":"\\mathbb{Z}^*","\\abs":"\\left\\lvert #1 \\right\\rvert","\\ac":"\\left\\{ #1 \\right\\}","\\affixe":"z_{#1}","\\aire":"\\mathcal{A}\\!\\left(#1\\right)","\\al":"\\alpha","\\ang":"\\left\\langle #1 \\right\\rangle","\\annotedown":"\\underbrace{#1}_{\\text{#2}}","\\annoteup":"\\overbrace{#1}^{\\text{#2}}","\\argu":"\\arg\\!\\left(#1\\right)","\\axeH":"\\rule{6em}{0.5pt}","\\axeV":"\\rule{0.5pt}{4em}","\\balck":"\\htmlClass{math-blank}{#1}","\\be":"\\beta","\\belongs":"\\in","\\bifleche":"\\xleftrightarrow{\\;#1\\;}","\\biginter":"\\bigcap","\\bigunion":"\\bigcup","\\blanck":"\\htmlClass{math-blank}{#1}","\\blank":"\\htmlClass{math-blank}{#1}","\\blue":"\\textcolor{##2447c7}{#1}","\\blueb":"\\textcolor{##2447c7}{\\textbf{#1}}","\\bouleblanche":"\\htmlClass{boule boule-blanche}{#1}","\\boulebleue":"\\htmlClass{boule boule-bleue}{#1}","\\boulejaune":"\\htmlClass{boule boule-jaune}{#1}","\\boulenoire":"\\htmlClass{boule boule-noire}{#1}","\\bouleorange":"\\htmlClass{boule boule-orange}{#1}","\\boulerouge":"\\htmlClass{boule boule-rouge}{#1}","\\bouleverte":"\\htmlClass{boule boule-verte}{#1}","\\bouleviolette":"\\htmlClass{boule boule-violette}{#1}","\\br":"\\left[ #1 \\right]","\\brdn":"\\underset{\\scriptstyle #1}{\\searrow}","\\brup":"\\overset{\\scriptstyle #1}{\\nearrow}","\\card":"\\text{Card}\\left(#1\\right)","\\carre":"\\square","\\ceil":"\\left\\lceil #1 \\right\\rceil","\\cercle":"\\bigcirc","\\ch":"\\cosh","\\circled":"\\htmlClass{circle-text}{#1}","\\cis":"\\cos #1 + i\\sin #1","\\cmark":"\\textcolor{##0f7a58}{\\checkmark}","\\comp":"\\complement_{#1}","\\conj":"\\overline{#1}","\\coord":"\\left(#1\\,;\\,#2\\right)","\\coordiii":"\\left(#1\\,;\\,#2\\,;\\,#3\\right)","\\cosq":"\\cos^2\\!#1","\\crd":"\\text{Card}\\left(#1\\right)","\\croiss":"\\nearrow","\\crossed":"\\cancel{#1}","\\cvto":"\\xrightarrow[#1 \\to #2]{}","\\d":"\\mathrm{d}","\\dbar":"\\htmlClass{var-dbar}{\\Vert}","\\dd":"\\frac{\\mathrm{d}}{\\mathrm{d}#1}","\\de":"\\delta","\\decroiss":"\\searrow","\\desix":"\\htmlClass{dice-face dice-#1}{}","\\dice":"\\htmlClass{dice-face dice-#1}{}","\\die":"\\htmlClass{dice-face dice-#1}{}","\\diff":"\\frac{\\mathrm{d}#1}{\\mathrm{d}#2}","\\dist":"d\\!\\left(#1,\\,#2\\right)","\\droite":"\\left(#1\\right)","\\dst":"\\displaystyle","\\dvg":"\\xrightarrow[#1 \\to #2]{} \\pm\\infty","\\e":"\\mathrm{e}","\\encadre":"\\fcolorbox{##2447c7}{##eff6ff}{$\\displaystyle #1$}","\\encadrerouge":"\\fcolorbox{##c4143c}{##fef2f2}{$\\displaystyle #1$}","\\encadrevert":"\\fcolorbox{##0f7a58}{##ecfdf5}{$\\displaystyle #1$}","\\eps":"\\varepsilon","\\eqdef":"\\stackrel{\\text{déf}}{=}","\\existsu":"\\exists !","\\expo":"#1\\,e^{i#2}","\\face":"\\htmlClass{coin coin-face}{F}","\\fleche":"\\xrightarrow{\\;#1\\;}","\\fledown":"\\htmlClass{var-arrow-down}{\\searrow}","\\fledownB":"\\htmlClass{var-arrow-down var-arrow-big}{\\Large\\searrow}","\\fleup":"\\htmlClass{var-arrow-up}{\\nearrow}","\\fleupB":"\\htmlClass{var-arrow-up var-arrow-big}{\\Large\\nearrow}","\\floor":"\\left\\lfloor #1 \\right\\rfloor","\\ga":"\\gamma","\\green":"\\textcolor{##0f7a58}{#1}","\\greenb":"\\textcolor{##0f7a58}{\\textbf{#1}}","\\highlight":"\\colorbox{##fef9c3}{$\\displaystyle #1$}","\\i":"\\mathrm{i}","\\id":"\\text{Id}","\\img":"\\text{Im}","\\impl":"\\implies","\\included":"\\subset","\\intR":"\\int_{-\\infty}^{+\\infty}","\\intab":"\\int_{#1}^{#2}","\\inter":"\\cap","\\interdit":"\\htmlClass{var-dbar var-dbar-big}{\\big\\Vert}","\\interval":"\\left[ #1 ; #2 \\right]","\\intervalco":"\\left[ #1 ; #2 \\right[","\\intervaloc":"\\left] #1 ; #2 \\right]","\\intervaloo":"\\left] #1 ; #2 \\right[","\\ker":"\\text{Ker}","\\la":"\\lambda","\\land":"\\wedge","\\limminf":"\\lim_{x \\to -\\infty}","\\limn":"\\lim_{n \\to +\\infty}","\\limpinf":"\\lim_{x \\to +\\infty}","\\limx":"\\lim_{x \\to #1}","\\lnot":"\\neg","\\loi":"\\hookrightarrow","\\longfleche":"\\xrightarrow{\\quad #1 \\quad}","\\lor":"\\vee","\\mapsmark":"\\xmapsto{\\;#1\\;}","\\mat":"\\begin{pmatrix} #1 \\end{pmatrix}","\\midpoint":"I_{#1#2}","\\minf":"-\\infty","\\module":"\\left|#1\\right|","\\moins":"\\htmlClass{sign-moins}{\\boldsymbol{-}}","\\naf":"\\xrightarrow{\\;\\scriptstyle #1\\;}","\\noeud":"\\htmlClass{tree-node}{#1}","\\norm":"\\left\\lVert #1 \\right\\rVert","\\norme":"\\left\\lVert \\overrightarrow{#1} \\right\\rVert","\\notbelongs":"\\notin","\\notincluded":"\\not\\subset","\\om":"\\omega","\\orange":"\\textcolor{##c47f06}{#1}","\\orangeb":"\\textcolor{##c47f06}{\\textbf{#1}}","\\pa":"\\left( #1 \\right)","\\parmark":"\\parallel","\\pchemin":"#1 \\times #2","\\pd":"\\frac{\\partial}{\\partial #1}","\\pdiff":"\\frac{\\partial #1}{\\partial #2}","\\perpmark":"\\perp","\\pgcd":"\\operatorname{pgcd}","\\phi":"\\varphi","\\pile":"\\htmlClass{coin coin-pile}{P}","\\pinf":"+\\infty","\\pink":"\\textcolor{##ec4899}{#1}","\\plan":"\\left(\\mathcal{#1}\\right)","\\plus":"\\htmlClass{sign-plus}{\\boldsymbol{+}}","\\point":"\\htmlClass{geo-point}{#1}","\\ppcm":"\\operatorname{ppcm}","\\prodin":"\\prod_{i=1}^{n}","\\ptmark":"\\bullet","\\purple":"\\textcolor{##5b3fd0}{#1}","\\purpleb":"\\textcolor{##5b3fd0}{\\textbf{#1}}","\\rank":"\\text{rg}","\\red":"\\textcolor{##c4143c}{#1}","\\redb":"\\textcolor{##c4143c}{\\textbf{#1}}","\\repere":"\\left(#1\\,; \\overrightarrow{#2}\\,, \\overrightarrow{#3}\\right)","\\repereijk":"\\left(#1\\,; \\overrightarrow{#2}\\,, \\overrightarrow{#3}\\,, \\overrightarrow{#4}\\right)","\\result":"\\boxed{#1}","\\rimpl":"\\Longleftarrow","\\scalaire":"\\overrightarrow{#1} \\cdot \\overrightarrow{#2}","\\seg":"\\left[#1\\right]","\\sh":"\\sinh","\\si":"\\sigma","\\sinq":"\\sin^2\\!#1","\\ssi":"\\Longleftrightarrow","\\st":"\\text{#1}","\\step":"\\htmlClass{circle-text}{#1}","\\sumin":"\\sum_{i=1}^{n}","\\suminf":"\\sum_{n=0}^{+\\infty}","\\sumkn":"\\sum_{k=0}^{n}","\\sys":"\\left\\{ \\begin{aligned} #1 \\end{aligned} \\right.","\\tag":"\\htmlClass{math-tag}{#1}","\\tanq":"\\tan^2\\!#1","\\teal":"\\textcolor{##14b8a6}{#1}","\\textcircled":"\\htmlClass{circle-text}{#1}","\\textrightarrow":"\\rightarrow","\\textsuperscript":"^{\\text{#1}}","\\th":"\\tanh","\\the":"\\theta","\\tr":"\\text{Tr}\\left( #1 \\right)","\\trans":"^\\mathsf{T}","\\trigo":"#1\\left(\\cos #2 + i\\sin #2\\right)","\\tsstrut":"\\rule[-0.6em]{0pt}{1.7em}","\\tvstrut":"\\rule[-1em]{0pt}{2.6em}","\\txt":"\\text{#1}","\\union":"\\cup","\\vect":"\\overrightarrow{#1}","\\vectoriel":"\\overrightarrow{#1} \\wedge \\overrightarrow{#2}","\\void":"\\varnothing","\\vol":"\\mathcal{V}\\!\\left(#1\\right)","\\xmark":"\\textcolor{##c4143c}{\\times}","\\zero":"\\htmlClass{sign-zero}{0}"};
  window.MATHIX_MACROS = MACROS;

  function hydrateMath() {
    if (typeof window.katex === 'undefined') return;
    var slots = document.querySelectorAll('.math-tex[data-tex]');
    for (var i = 0; i < slots.length; i++) {
      var el = slots[i];
      if (el.dataset.rendered === '1') continue;
      var tex = el.dataset.tex || '';
      var displayMode = el.dataset.display === '1';
      try {
        el.innerHTML = window.katex.renderToString(tex, {
          displayMode: displayMode,
          throwOnError: false,
          strict: false,
          trust: true,
          macros: MACROS
        });
      } catch (e) {
        el.textContent = tex;
      }
      el.dataset.rendered = '1';
    }
  }

  function wireInteractiveBlanks() {
    document.addEventListener('click', function (ev) {
      var t = ev.target;
      if (!(t instanceof Element)) return;
      var blank = t.closest('.math-blank');
      if (blank) {
        var revealed = blank.classList.toggle('revealed');
        blank.setAttribute('aria-pressed', String(revealed));
        return;
      }
      var lex = t.closest('.lexicon-term');
      if (lex) {
        var open = lex.getAttribute('aria-pressed') !== 'true';
        lex.setAttribute('aria-pressed', String(open));
        lex.classList.toggle('is-open', open);
      }
    });
    document.addEventListener('keydown', function (ev) {
      if (ev.key !== 'Enter' && ev.key !== ' ') return;
      var active = document.activeElement;
      if (active instanceof Element && active.classList.contains('math-blank')) {
        ev.preventDefault();
        var revealed = active.classList.toggle('revealed');
        active.setAttribute('aria-pressed', String(revealed));
      }
    });
  }

  function wireToolbar() {
    var main = document.getElementById('les');
    var btnAll = document.getElementById('sf-toggle-all');
    if (btnAll && main) {
      var allOpen = true;
      btnAll.addEventListener('click', function () {
        allOpen = !allOpen;
        var list = main.querySelectorAll('details.blk, details.app-sol:not([data-bulk-exclude="1"])');
        for (var i = 0; i < list.length; i++) list[i].open = allOpen;
        btnAll.textContent = allOpen ? 'Tout replier' : 'Tout déplier';
      });
    }
    var btnBlanks = document.getElementById('sf-toggle-blanks');
    if (btnBlanks && main) {
      var allRevealed = false;
      btnBlanks.addEventListener('click', function () {
        allRevealed = !allRevealed;
        main.classList.toggle('reveal-all-blanks', allRevealed);
        var blanks = main.querySelectorAll('.math-blank');
        for (var i = 0; i < blanks.length; i++) {
          blanks[i].classList.toggle('revealed', allRevealed);
          blanks[i].setAttribute('aria-pressed', String(allRevealed));
        }
        btnBlanks.textContent = allRevealed ? 'Masquer les blancs' : 'Révéler les blancs';
      });
    }
    var btnTheme = document.getElementById('sf-theme');
    if (btnTheme) {
      btnTheme.addEventListener('click', function () {
        var cur = document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light';
        var next = cur === 'dark' ? 'light' : 'dark';
        document.documentElement.dataset.theme = next;
        try {
          var p = JSON.parse(localStorage.getItem('mathplus:profile') || '{}');
          p.theme = next;
          localStorage.setItem('mathplus:profile', JSON.stringify(p));
        } catch (e) {}
      });
    }
    var btnPrint = document.getElementById('sf-print');
    if (btnPrint) {
      btnPrint.addEventListener('click', function () { window.print(); });
    }
  }

  function boot() {
    hydrateMath();
    wireInteractiveBlanks();
    wireToolbar();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot);
  } else {
    boot();
  }
})();
