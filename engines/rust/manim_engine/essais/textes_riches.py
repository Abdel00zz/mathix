from manim import *


class Textes(Scene):
    def construct(self):
        t = Text("Un théorème célèbre", t2c={"théorème": BLUE, "[-7:]": RED}, t2w={"célèbre": BOLD}, t2s={"Un": ITALIC}, font_size=44).to_edge(UP)
        self.play(AddTextLetterByLetter(t, time_per_char=0.05))
        p = Paragraph("Dans un triangle rectangle,", "le carré de l'hypoténuse", "vaut la somme des carrés.", alignment="center", line_spacing=1, font_size=30)
        self.play(FadeIn(p, shift=UP))
        self.play(p[1].animate.set_color(YELLOW))
        self.play(FadeOut(p))
        m = MarkupText('Texte <b>gras</b>, <i>italique</i>, <span foreground="yellow">jaune</span> et H<sub>2</sub>O', font_size=34)
        self.play(Write(m))
        self.play(Unwrite(m, reverse=False))
        f = MathTex(r"\underbrace{1+\frac{1}{2^2}+\frac{1}{3^2}+\cdots}_{\text{somme infinie}}", "=", r"\sum_{n=1}^{\infty}\frac{1}{n^2}", "=", r"\frac{\pi^2}{6}")
        self.play(Write(f), run_time=2)
        self.play(f[4].animate.set_color(YELLOW).scale(1.4))
        g = MathTex(r"\left\lfloor \frac{x}{\sqrt[3]{1+\dfrac{1}{y}}} \right\rfloor \xrightarrow[n\to\infty]{\text{p.s.}} \oint_{\partial\Omega} \vec{F}\cdot\mathrm{d}\vec{r} = \iint_{\Omega}\left(\frac{\partial Q}{\partial x}-\frac{\partial P}{\partial y}\right)\mathrm{d}A", font_size=36)
        h = MathTex(r"\begin{aligned} (a+b)^3 &= (a+b)(a+b)^2 \\ &= a^3+3a^2b+3ab^2+b^3 \end{aligned}", font_size=36)
        mat = MathTex(r"\begin{vmatrix} a & b & c\\ d & e & f\\ g & h & i\end{vmatrix} = \begin{pmatrix} \cos\theta & -\sin\theta \\ \sin\theta & \cos\theta \end{pmatrix}^{-1}", font_size=34)
        self.play(FadeOut(f), FadeIn(VGroup(g, h, mat).arrange(DOWN, buff=0.4)))
        l = BulletedList("Premier point", "Deuxième point", r"Troisième : $x^2$", height=2).to_corner(DL)
        self.play(FadeOut(g, h, mat), Write(l))
        self.play(l.fade_all_but(1) or Wait(0.1)) if False else l.fade_all_but(1)
        self.wait()
        titre = Title("Conclusion", include_underline=True, underline_buff=0.2)
        self.play(FadeOut(t), Write(titre))
        self.wait()
