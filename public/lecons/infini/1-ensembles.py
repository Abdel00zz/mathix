#! description {Les nombres de 1 à 12 se rangent dans deux cercles : les nombres pairs et les multiples de 3. Les nombres 6 et 12 sont dans les deux. On éclaire l'intersection, puis la réunion.}
class Ensembles(Scene):
    def construct(self):
        k = TOUT
        r, a, b = 2.2 * k, p(-1.35, 0.35) * k, p(1.35, 0.35) * k
        J = {i: jeton(i, p((i - 6.5) * 0.72, -2.75) * k) for i in range(1, 13)}
        ou = {2: (-2.7, 1.35), 4: (-1.35, 1.75), 8: (-2.85, 0.2), 10: (-1.5, 0.35), 3: (2.5, 1.25), 9: (2.4, -0.5), 6: (0, 1.0), 12: (0, -0.35)}
        A = Circle(radius=r, color=CIEL, stroke_width=6, fill_color=CIEL, fill_opacity=0.22).move_to(a)
        B = Circle(radius=r, color=CORAIL, stroke_width=6, fill_color=CORAIL, fill_opacity=0.22).move_to(b)
        la, lb = lettre("A", 54, CIEL, p(-3.55, 2.15) * k), lettre("B", 54, CORAIL, p(3.55, 2.15) * k)
        self.next_section("Prenons les nombres de $1$ à $12$. Rangeons-les selon deux règles.")
        for i in range(1, 13):
            if i % 3 == 1:
                self.add_sound(f"goutte {2 + i // 3}")
            self.play(FadeIn(J[i]), run_time=0.16)
        self.wait(1.7)

        def va(L):
            for n, i in enumerate(L):
                self.add_sound(f"goutte {2 + n}")
                self.play(J[i].animate.move_to(p(*ou[i]) * k), run_time=0.42, rate_func=DOUX)
        self.next_section(r"\definition{Un \textbf{ensemble} est fixé par ses éléments. Ici, $A$ contient les nombres pairs.}")
        self.play(FadeIn(A), FadeIn(la), run_time=0.6)
        va([2, 4, 8, 10])
        self.play(J[6].animate.move_to(p(-0.6, 1.0) * k), J[12].animate.move_to(p(-0.6, -0.5) * k), run_time=0.6, rate_func=DOUX)
        self.wait(2.0)

        self.next_section("$B$ contient les multiples de $3$. Deux nombres sont dans $A$ et dans $B$.")
        self.play(FadeIn(B), FadeIn(lb), run_time=0.6)
        va([3, 9, 6, 12])
        self.wait(1.9)

        t = np.arccos(1.35 / 2.2)
        lune = plein([b + r * p(np.cos(PI - t + 2 * t * i / 40), np.sin(PI - t + 2 * t * i / 40)) for i in range(41)] + [a + r * p(np.cos(-t + 2 * t * i / 40), np.sin(-t + 2 * t * i / 40)) for i in range(41)], OR, 0.85)
        self.next_section(r"\definition{L’\textbf{intersection} $A\cap B$ réunit les éléments communs aux deux ensembles.}")
        self.add_sound("cloche 3")
        self.play(FadeIn(lune), run_time=0.8)
        self.wait(3.2)

        self.next_section(r"\definition{La \textbf{réunion} $A\cup B$ prend tout ce qui est dans l’un au moins.}")
        self.add_sound("cloche 5")
        tout = plein([a + r * p(np.cos(t + (TAU - 2 * t) * i / 60), np.sin(t + (TAU - 2 * t) * i / 60)) for i in range(61)] + [b + r * p(np.cos(-PI + t + (TAU - 2 * t) * i / 60), np.sin(-PI + t + (TAU - 2 * t) * i / 60)) for i in range(61)], OR, 0.85)
        self.play(FadeOut(lune), FadeIn(tout), run_time=0.8)
        self.wait(3.2)

        self.next_section(r"\attention{L’ordre ne compte pas, les répétitions non plus : $\{1;2;2\}=\{2;1\}$.}")
        self.play(FadeOut(tout), run_time=0.4)
        T = [2, 4, 10, 8]
        self.add_sound("glisse 3 5 2")
        self.play(*[J[T[i]].animate.move_to(p(*ou[T[(i + 1) % 4]]) * k) for i in range(4)], J[3].animate.move_to(p(*ou[9]) * k), J[9].animate.move_to(p(*ou[3]) * k), run_time=1.5, rate_func=DOUX)
        self.wait(2.8)
