#! description {Le coin B d'une feuille carrée se rabat sur le milieu M du côté opposé. Le côté plié coupe le bord gauche en Q, au tiers de sa hauteur.}
class Tiers(ThreeDScene):
    def construct(self):
        A, B, C, D = p(-2, -2), p(2, -2), p(2, 2), p(-2, 2)
        F = [A, B, C, D]
        M, P, E = p(0, 2), p(2, 0.5), p(-2, -1.5)
        X = image(A, P, E)
        Q = p(-2, -2 + 4 / 3)
        self.set_camera_orientation(phi=0, theta=-90 * DEGREES, zoom=1.3 * TOUT)
        a = ValueTracker(0.0)
        f = always_redraw(lambda: pliee(F, P, E, a.get_value()))

        def nom(t, q, dx, dy, c=IVOIRE):
            return lettre(t, 38, c, q + p(dx, dy))
        self.next_section(r"\application{Partageons le côté d’un carré en trois parts égales, avec un seul pli.}")
        n = VGroup(nom("A", A, -0.26, -0.2), nom("B", B, 0.26, -0.2), nom("C", C, 0.26, 0.2), nom("D", D, -0.26, 0.2))
        self.add(f)
        self.play(FadeIn(n), run_time=0.6)
        self.wait(2.6)

        self.next_section("Prenons $1$ pour côté. Rabattons $B$ sur le milieu $M$ du côté opposé.")
        m = VGroup(point(M, CORAIL, 0.1), nom("M", M, 0, 0.32, CORAIL))
        self.play(FadeIn(m), run_time=0.4)
        self.move_camera(phi=40 * DEGREES, theta=-80 * DEGREES, run_time=0.7, rate_func=DOUX)
        self.add_sound("glisse 2 6 3")
        self.play(a.animate.set_value(PLAT), FadeOut(n[0], n[1]), run_time=2.0, rate_func=DOUX)
        self.move_camera(phi=0, theta=-90 * DEGREES, run_time=0.9, rate_func=DOUX)

        self.next_section("Le pli coupe $[BC]$ en $P$, et $PM=PB$. Posons $x=PC$ : alors $PM=1-x$.")
        s = [ligne(P, C, OR, 7), ligne(P, M, CORAIL, 7), ligne(M, C, IVOIRE, 6)]
        self.play(FadeIn(point(P), nom("P", P, 0.26, -0.1)), run_time=0.4)
        self.add_sound("cloche 2")
        self.play(Create(s[0]), FadeIn(nom("x", (P + C) / 2, 0.24, 0, OR)), run_time=0.7)
        self.play(Create(s[1]), FadeIn(nom("1-x", (P + M) / 2, -0.42, -0.24, "#D9563D")), run_time=0.7)
        self.play(Create(s[2]), FadeIn(nom(r"\tfrac12", (M + C) / 2, 0, 0.36)), run_time=0.6)
        self.wait(1.5)

        self.next_section(r"\ligne[On a]{x^2+\left(\dfrac12\right)^2=(1-x)^2}{Pythagore, dans le triangle rectangle $MCP$.}")
        self.add_sound("goutte 2")
        self.play(Create(droit(C, M, P)), run_time=0.5)
        self.wait(2.7)
        self.next_section(r"\ligne{\iff 2x=\dfrac34}{On développe, et les carrés de $x$ s’en vont.}")
        self.add_sound("goutte 3")
        self.wait(2.6)
        self.next_section(r"\resultat[Donc]{x=\dfrac38}{}")
        self.add_sound("accord 2")
        self.wait(2.0)

        self.next_section("Les triangles $MCP$ et $QDM$ ont les mêmes angles : leurs côtés sont proportionnels.")
        self.play(FadeIn(point(Q, OR, 0.1), nom("Q", Q, -0.28, 0, OR)), run_time=0.4)
        self.add_sound("cloche 4")
        self.play(Create(ligne(M, Q, CORAIL, 7)), Create(ligne(D, M, IVOIRE, 6)), Create(ligne(Q, D, OR, 7)), run_time=1.0)
        self.play(Create(droit(D, M, Q)), run_time=0.4)
        self.wait(2.0)

        self.next_section(r"\ligne[Alors]{\dfrac{DQ}{DM}=\dfrac{CM}{CP}}{Le grand côté de l’angle droit sur le petit, dans chaque triangle.}")
        self.add_sound("goutte 2")
        self.wait(3.2)
        self.next_section(r"\ligne{\iff DQ=\dfrac12\times\dfrac{1/2}{3/8}}{$DM$ et $CM$ valent un demi.}")
        self.add_sound("goutte 3")
        self.wait(2.6)
        self.next_section(r"\resultat[Donc]{DQ=\dfrac23}{}")
        self.add_sound("accord 5")
        self.wait(2.0)

        self.next_section(r"Il reste $QA=\dfrac13$ : le côté est partagé en trois.")
        u = p(-0.62, 0)
        self.play(*[Create(ligne(D + u - p(0, 4 * i / 3 + 0.05), D + u - p(0, 4 * (i + 1) / 3 - 0.05), OR, 7)) for i in range(3)], run_time=1.0)
        self.wait(1.4)
