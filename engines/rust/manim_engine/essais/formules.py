from manim import *


class Formules(Scene):
    def construct(self):
        titre = Tex(r"Une \textbf{égalité} remarquable, $a>b$")
        base = MathTex(r"\sum_{n=1}^\infty \frac{1}{n^2} = \frac{\pi^2}{6}")
        VGroup(titre, base).arrange(DOWN)
        self.play(Write(titre), FadeIn(base, shift=DOWN))
        nouveau = Tex("Transformation").to_corner(UP + LEFT)
        self.play(Transform(titre, nouveau), LaggedStart(*[FadeOut(o, shift=DOWN) for o in base]))
        grille = NumberPlane()
        self.play(Create(grille, run_time=1, lag_ratio=0.1))
        grille.prepare_for_nonlinear_transform()
        self.play(grille.animate.apply_function(lambda p: p + np.array([np.sin(p[1]), np.sin(p[0]), 0])), run_time=1.5)
        self.play(FadeOut(grille, titre))

        texte = MathTex(r"\frac{d}{dx}f(x)g(x)=", r"f(x)\frac{d}{dx}g(x)", "+", r"g(x)\frac{d}{dx}f(x)")
        self.play(Write(texte))
        c1 = SurroundingRectangle(texte[1], buff=0.1)
        c2 = SurroundingRectangle(texte[3], buff=0.1)
        self.play(Create(c1))
        self.play(ReplacementTransform(c1, c2))
        self.play(FadeOut(texte, c2))

        e1 = MathTex("{{x}}^2", "+", "{{y}}^2", "=", "{{z}}^2")
        e2 = MathTex("{{a}}^2", "+", "{{b}}^2", "=", "{{c}}^2")
        e3 = MathTex("{{a}}^2", "=", "{{c}}^2", "-", "{{b}}^2")
        self.add(e1)
        self.play(TransformMatchingTex(e1, e2))
        self.play(TransformMatchingTex(e2, e3))
        m = Matrix([[1, 2], [0, r"\pi"]], left_bracket="(", right_bracket=")").next_to(e3, DOWN)
        s = MathTex(r"\begin{cases} x+y=3 \\ x-y=1 \end{cases}", r"\iff", r"\begin{pmatrix}1&1\\1&-1\end{pmatrix}\begin{pmatrix}x\\y\end{pmatrix}=\begin{pmatrix}3\\1\end{pmatrix}").to_edge(UP)
        al = MathTex(r"(x+1)^2 &= x^2+2x+1 \\ &= x(x+2)+1").to_edge(DOWN)
        self.play(Write(m), FadeIn(s), Write(al))
        self.play(m.animate.set_column_colors(RED, BLUE), Circumscribe(m.get_rows()[0]))
        code = Tex(r"$\overrightarrow{AB}\cdot\vec{u}$", r"$\sqrt[3]{8}=2$", r"$\lim\limits_{x\to 0^+}\ln x=-\infty$", r"$\displaystyle\int_0^{\pi}\sin t\,\mathrm{d}t$", arg_separator=r"\quad").scale(0.8)
        self.clear()
        self.play(Write(code), run_time=2)
