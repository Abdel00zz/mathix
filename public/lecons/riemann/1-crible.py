#! description {Cent cases numérotées. Les multiples de 2, 3, 5 et 7 s'éteignent vague après vague. Il reste vingt-cinq nombres dorés, placés sans rythme visible.}
class Crible(Scene):
    def construct(self):
        c = 0.66 if not HAUT else 0.76
        P = premiers(100)

        def ici(n):
            return p(((n - 1) % 10 - 4.5) * c, (4.5 - (n - 1) // 10) * c)
        N = {n: MathTex(str(n), font_size=30, color=IVOIRE).move_to(ici(n)) for n in range(1, 101)}
        cadre = RoundedRectangle(width=10 * c + 0.1, height=10 * c + 0.1, corner_radius=0.16, stroke_color=GRIS, stroke_width=GUIDE, stroke_opacity=0.5, fill_opacity=0)

        def anneau(n, couleur):
            return Circle(radius=0.46 * c, color=couleur, stroke_width=CONSTRUIT).move_to(ici(n))

        self.next_section("Voici les cent premiers entiers. Lesquels se divisent seulement par $1$ et par eux-mêmes ?")
        self.add_sound("souffle 2")
        self.play(FadeIn(cadre), LaggedStart(*[FadeIn(N[n]) for n in range(1, 101)], lag_ratio=0.02), run_time=1.8)
        self.wait(3.0)

        def retire(q, note, d):
            """Le nombre q reste ; ses autres multiples s'éteignent, du plus petit au plus grand."""
            M = [m for m in range(2 * q, 101, q) if min(x for x in P if m % x == 0) == q]
            self.add_sound(f"goutte {note}")
            self.play(FadeIn(anneau(q, OR)), N[q].animate.set_color(OR), run_time=0.4)
            self.play(LaggedStart(*[N[m].animate.set_opacity(0.13) for m in M], lag_ratio=0.06), run_time=d)

        self.next_section("Gardons $2$, et retirons tous ses autres multiples.")
        retire(2, 2, 2.0)
        self.wait(1.2)
        self.next_section("Même travail avec $3$, puis $5$, puis $7$.")
        retire(3, 3, 1.4)
        retire(5, 5, 0.9)
        retire(7, 7, 0.7)
        self.wait(0.8)

        reste = [q for q in P if q > 7]
        self.next_section(r"\definition{Un nombre \textbf{premier} a exactement deux diviseurs : $1$ et lui-même.}")
        self.add_sound("accord 4")
        self.play(LaggedStart(*[AnimationGroup(N[q].animate.set_color(OR), FadeIn(anneau(q, OR))) for q in reste], lag_ratio=0.05), run_time=1.8)
        self.wait(3.2)

        self.next_section(r"\attention{$1$ n’est pas premier : il a \textbf{un seul} diviseur.}")
        un = anneau(1, CORAIL)
        self.add_sound("goutte 1")
        self.play(N[1].animate.set_color(CORAIL), Create(un), run_time=0.7)
        self.wait(3.0)

        self.next_section("Il reste $25$ nombres premiers. Leurs places ne suivent aucun rythme visible.")
        self.play(N[1].animate.set_opacity(0.13), FadeOut(un), run_time=0.4)
        for i, q in enumerate(P[:12]):
            self.add_sound(f"cloche {1 + q % 9}")
            self.play(Indicate(N[q], scale_factor=1.35, color=OR), run_time=0.3)
        self.wait(1.6)
