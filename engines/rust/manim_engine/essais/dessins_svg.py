from manim import *

LOGO = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 120">
 <defs><linearGradient id="g"><stop offset="0" stop-color="#f55"/><stop offset="1" stop-color="#55f"/></linearGradient><path id="p" d="M10 10h20v20h-20z"/></defs>
 <g transform="translate(20 10) rotate(5)"><rect x="0" y="0" width="60" height="40" rx="8" fill="#3498db" stroke="#fff" stroke-width="2"/>
 <circle cx="100" cy="30" r="22" fill="none" stroke="orange" stroke-width="4"/><ellipse cx="100" cy="30" rx="10" ry="16" fill="tomato" opacity=".6"/></g>
 <path d="M20 100 Q 60 60 100 100 T 180 100" fill="none" stroke="#2ecc71" stroke-width="3" stroke-linecap="round"/>
 <path d="M130 60 a 20 12 30 1 0 30 8 z" fill="gold"/><use href="#p" x="150" y="0" fill="purple"/><polyline points="10,60 30,80 50,60 70,80" style="fill:none;stroke:#e74c3c;stroke-width:2"/>
</svg>"""


class Dessins(Scene):
    def construct(self):
        s = SVGMobject(LOGO, height=5)
        self.play(DrawBorderThenFill(s), run_time=2)
        self.play(s.animate.arrange_in_grid(2, buff=0.4)) if len(s) > 3 else None
        self.play(s[0].animate.set_fill(GREEN), Rotate(s, PI / 8))
        t = MathTex(r"\mathbb{R}", font_size=300)
        self.play(ReplacementTransform(s, t))
        c = t[0][0]
        pts = VGroup(*[Dot(p, 0.03, color=RED) for p in c.get_anchors()[::3]])
        self.play(LaggedStartMap(FadeIn, pts, lag_ratio=0.02))
        m = VMobject(color=YELLOW, stroke_width=6)
        m.pointwise_become_partial(c, 0.1, 0.45)
        self.play(Create(m))
        self.play(MoveAlongPath(Dot(color=GREEN), c), run_time=2)
        self.wait()
