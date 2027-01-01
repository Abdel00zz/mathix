#! description {Quatre triangles rectangles identiques sont posés dans un cadre carré. Le vide forme un carré doré. Deux pièces se déplacent : le même vide forme alors deux carrés plus petits. Puis un triangle s'ouvre et se ferme, avec un carré sur chaque côté.}
class Pythagore(ThreeDScene):
    def construct(self):
        k, a, b = 0.86 * TOUT, 3, 4
        o = p(-3.5, -3.5)
        T = [[(0, 0), (a, 0), (0, b)], [(a + b, 0), (a + b, a), (a, 0)], [(a + b, a + b), (b, a + b), (a + b, a)], [(0, a + b), (0, b), (b, a + b)]]

        def ici(x, y, z=0.0):
            return k * (p(x, y, z) + o * p(1, 1, 0))

        # Vues de dessus, les pièces s'amincissent : leurs côtés se posent exactement sur ceux du vide.
        plat, debout = 0.015, 0.36
        epais = ValueTracker(debout)
        pieces = []

        def piece(i, d=ORIGIN):
            """Un triangle épais, posé dans le cadre puis déplacé de d."""
            e = epais.get_value()
            B = [ici(x + d[0], y + d[1], d[2]) for x, y in T[i]]
            H = [q + p(0, 0, k * e) for q in B]
            g = VGroup(carreau(H, CIEL))
            for j in range(3):
                g.add(carreau([B[j], B[(j + 1) % 3], H[(j + 1) % 3], H[j]], "#2F7FC0"))
            return g.add(fil([*H, H[0]], IVOIRE, 3.5))
        fond = carreau([ici(0, 0), ici(7, 0), ici(7, 7), ici(0, 7)], OR).couche("fond")
        cadre = fil([ici(0, 0), ici(7, 0), ici(7, 7), ici(0, 7), ici(0, 0)], IVOIRE, 7).couche("grille")
        self.set_camera_orientation(phi=58 * D, theta=-62 * D, zoom=0.92)
        self.next_section("Posons quatre triangles rectangles identiques dans un cadre carré.")
        self.play(FadeIn(fond), FadeIn(cadre), run_time=0.6)
        for i in range(4):
            h = ValueTracker(2.6)
            q = always_redraw(lambda i=i, h=h: piece(i, p(0, 0, h.get_value())))
            self.add(q)
            self.add_sound(f"goutte {2 + i}")
            self.play(h.animate.set_value(0), run_time=0.62, rate_func=rate_functions.ease_out_cubic)
            self.remove(q)
            q = always_redraw(lambda i=i: piece(i))
            self.add(q)
            pieces.append(q)
        self.wait(0.7)

        self.next_section("Vu de dessus, le vide est un carré. Son côté est le grand côté du triangle.")
        self.move_camera(phi=0, theta=-90 * D, zoom=1, added_anims=[epais.animate.set_value(plat)], run_time=1.8, rate_func=DOUX)
        c2 = lettre("c^2", 72, NUIT, ici(3.5, 3.5))
        self.add_sound("cloche 3")
        self.play(FadeIn(c2), run_time=0.6)
        self.wait(2.4)

        self.next_section(r"\definition{L’\textbf{hypoténuse} est le côté opposé à l’angle droit.}")
        z = 0.03
        hyp = fil([ici(3, 0, z), ici(0, 4, z)], CORAIL, 10).set_glow(0.25, 0.4)
        droit = fil([ici(0.42, 0, z), ici(0.42, 0.42, z), ici(0, 0.42, z)], IVOIRE, 5)
        self.play(Create(droit), run_time=0.5)
        self.add_sound("cloche 5")
        self.play(Create(hyp), run_time=0.9)
        self.wait(2.8)

        self.next_section("Déplaçons deux triangles. Le cadre ne change pas, donc le vide garde son aire.")
        self.play(FadeOut(hyp), FadeOut(droit), FadeOut(c2), run_time=0.4)
        self.move_camera(phi=52 * D, theta=-66 * D, zoom=0.94, added_anims=[epais.animate.set_value(debout)], run_time=1.2, rate_func=DOUX)
        for i, v in ((3, p(a, -b)), (2, p(-b, -a))):
            s = ValueTracker(0.0)
            self.remove(pieces[i])
            q = always_redraw(lambda i=i, v=v, s=s: piece(i, s.get_value() * v + p(0, 0, 1.5 * np.sin(PI * s.get_value()))))
            self.add(q)
            self.add_sound("glisse 2 5 2")
            self.play(s.animate.set_value(1), run_time=1.5, rate_func=DOUX)
            self.add_sound("goutte 3")
        self.wait(0.4)

        self.next_section(r"\propriete{Théorème de Pythagore : dans un triangle rectangle, $\mathbf{a^2+b^2=c^2}$.}")
        self.move_camera(phi=0, theta=-90 * D, zoom=1, added_anims=[epais.animate.set_value(plat)], run_time=1.5, rate_func=DOUX)
        self.add_sound("accord 4")
        bords = VGroup(*[fil([ici(x, y), ici(x + c, y), ici(x + c, y + c), ici(x, y + c), ici(x, y)], CORAIL, 7) for x, y, c in ((0, 4, 3), (3, 3, 4))])
        self.play(Create(bords), FadeIn(lettre("a^2", 72, NUIT, ici(1.5, 5.5))), FadeIn(lettre("b^2", 72, NUIT, ici(5, 5))), run_time=0.9)
        self.wait(3.0)

        self.next_section(r"\attention{Sans angle droit, cette égalité est \textbf{fausse}.}")
        self.clear()
        g = ValueTracker(90.0)
        A, B, m = 1.5 * TOUT, 2.0 * TOUT, p(-0.8, -0.75) * TOUT

        def trois():
            C, X, Y = m, m + p(B, 0), m + polaire(A, g.get_value())

            def carre(P, Q):
                n = p(Q[1] - P[1], P[0] - Q[0])
                return [P, Q, Q + n, P + n]
            juste = abs(g.get_value() - 90) < 0.6
            r = VGroup(plein(carre(C, X), CIEL, 0.85, IVOIRE, 3), plein(carre(Y, C), CIEL, 0.85, IVOIRE, 3),
                       plein(carre(X, Y), OR if juste else CORAIL, 0.9, IVOIRE, 3), plein([C, X, Y], NUIT, 0.75, IVOIRE, 4))
            if juste:
                r.add(fil([C + p(0.24, 0), C + p(0.24, 0.24), C + p(0, 0.24)], IVOIRE, 3))
            return r
        self.play(FadeIn(always_redraw(trois)), run_time=0.5)
        self.wait(0.4)
        self.add_sound("grave")
        self.play(g.animate.set_value(58), run_time=1.3, rate_func=DOUX)
        self.play(g.animate.set_value(122), run_time=2.0, rate_func=DOUX)
        self.wait(1.2)
