from manim import *

class Preuve(Scene):
    def construct(self):
        T = TexTemplate()
        T.add_to_preamble(r"\newcommand{\R}{\mathbb{R}}\DeclareMathOperator{\tr}{tr}")
        lignes = [
            r"\int_0^\infty e^{-x^2}\,\mathrm{d}x = I",
            r"I^2 = \int_0^\infty\!\!\int_0^\infty e^{-(x^2+y^2)}\,\mathrm{d}x\,\mathrm{d}y",
            r"I^2 = \int_0^{\pi/2}\!\!\int_0^\infty e^{-r^2}\,r\,\mathrm{d}r\,\mathrm{d}\theta",
            r"I^2 = \frac{\pi}{2}\left[-\frac{1}{2}e^{-r^2}\right]_0^\infty = \frac{\pi}{4}",
            r"\boxed{\int_0^\infty e^{-x^2}\,\mathrm{d}x = \frac{\sqrt{\pi}}{2}}",
        ]
        eq = VGroup(*[MathTex(l, tex_template=T, font_size=40) for l in lignes]).arrange(DOWN, buff=0.35, aligned_edge=LEFT).to_edge(LEFT)
        for a, b in zip([None, *eq], eq):
            self.play(Write(b) if a is None else TransformMatchingShapes(a.copy(), b), run_time=1)
        bras = Brace(eq[1:4], RIGHT)
        self.play(GrowFromCenter(bras), Write(bras.get_text("passage en polaires", buff=0.2)))
        t = MathTex(r"\begin{cases} x = r\cos\theta \\ y = r\sin\theta \end{cases}", r"\quad", r"\left|\begin{matrix}\cos\theta & -r\sin\theta\\ \sin\theta & r\cos\theta\end{matrix}\right| = r", font_size=32).to_corner(UR)
        t.set_color_by_tex("cases", YELLOW)
        self.play(FadeIn(t, shift=LEFT))
        u = MathTex(r"A", "=", r"\sum_{i=1}^{n}", "a_i", r"\otimes", "b_i", substrings_to_isolate=["a_i", "b_i"], font_size=48).to_corner(DR)
        v = MathTex(r"\sum_{j=1}^{n}", "a_j", r"\otimes", "b_j", "=", "A", font_size=48).move_to(u)
        self.play(Write(u))
        self.play(TransformMatchingTex(u, v, path_arc=PI / 3, key_map={"a_i": "a_j", "b_i": "b_j"}))
        w = MathTex(r"\underbrace{\overbrace{a+b}^{n}+\cdots}_{\text{somme}}\ \xrightarrow[n\to\infty]{\text{p.s.}}\ \widehat{\theta}\ \ \oint_{\partial\Omega}\ \iiint_V\ \sqrt[3]{\tfrac{x}{y}}\ \mathcal{L}\ \mathfrak{g}\ \mathscr{F}\ \aleph_0", font_size=34).to_edge(DOWN)
        self.play(FadeIn(w))
        self.play(Circumscribe(eq[-1], color=GREEN, fade_out=True), Wiggle(eq[-1]))
        self.wait()
