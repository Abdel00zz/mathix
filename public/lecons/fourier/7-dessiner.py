#! description {Des roues posées l'une au bord de l'autre dessinent une étoile à huit branches, puis la lettre pi. La caméra suit la plume.}
class Dessiner(MovingCameraScene):
    def construct(self):
        k = 0.66 if HAUT else 1.0
        cadre, l = self.camera.frame, self.camera.frame.width

        def transforme(P):
            """Les roues qui passent par les points P : vitesse, rayon et départ de chacune, les plus grandes d'abord."""
            n = len(P)
            X, Y = np.array([q[0] for q in P]), np.array([q[1] for q in P])
            J, Q = np.arange(n), []
            for f in range(-(n // 2) + 1, n // 2):
                a = TAU * f * J / n
                x, y = np.mean(X * np.cos(a) + Y * np.sin(a)), np.mean(Y * np.cos(a) - X * np.sin(a))
                Q.append((f, float(np.hypot(x, y)), float(np.arctan2(y, x))))
            return [q for q in Q if q[0] == 0][0], sorted([q for q in Q if q[0] != 0 and q[1] > 1e-4], key=lambda q: -q[1])

        def centres(c0, Q, t):
            x, y = c0[1] * np.cos(c0[2]), c0[1] * np.sin(c0[2])
            P = [p(x, y)]
            for f, r, a in Q:
                x, y = x + r * np.cos(TAU * f * t + a), y + r * np.sin(TAU * f * t + a)
                P.append(p(x, y))
            return P

        def plume(c0, Q, T):
            x, y = c0[1] * np.cos(c0[2]) + 0 * T, c0[1] * np.sin(c0[2]) + 0 * T
            for f, r, a in Q:
                x, y = x + r * np.cos(TAU * f * T + a), y + r * np.sin(TAU * f * T + a)
            return [p(a, b) for a, b in zip(x, y)]

        def chaine(c0, Q, t):
            P = centres(c0, Q, t)
            G = VGroup(*[cercle(P[i], Q[i][1], CIEL, 2.6, 0.7) for i in range(len(Q)) if Q[i][1] > 0.02])
            return G.add(fil(P, IVOIRE, 3.5), Dot(P[-1], radius=0.09 * k, color=CORAIL))

        # L'étoile à huit branches : deux carrés croisés, suivis par leur bord.
        R = 2.35 * k
        creux = R * np.cos(45 * D) / np.cos(22.5 * D)
        S = [polaire(R if i % 2 == 0 else creux, 22.5 * i) for i in range(17)]
        bord = [S[i] + (S[i + 1] - S[i]) * j / 20 for i in range(16) for j in range(20)]
        c0, Q = transforme(bord)
        t, m = ValueTracker(0.0), ValueTracker(1.0)
        fixe = fil(S, IVOIRE, 3, 0.55)

        def trait(n):
            return fil(plume(c0, Q[:n], np.linspace(0, t.get_value(), max(2, int(360 * t.get_value())))), OR, 6)

        self.next_section("Voici une étoile à huit branches. Des roues peuvent-elles la dessiner ?")
        self.add_sound("corde 3")
        self.play(Create(fixe), run_time=1.6)
        self.wait(2.0)

        self.next_section("Une seule roue trace un cercle.")
        un = always_redraw(lambda: VGroup(trait(1), chaine(c0, Q[:1], t.get_value())))
        self.add(un)
        self.add_sound("glisse 2 4 2")
        self.play(t.animate.set_value(1.0), run_time=2.4, rate_func=DOUX)

        self.next_section("Ajoutons une petite roue. Elle tourne sept fois plus vite, et dans \\textbf{l’autre sens}.")
        self.remove(un)
        t.set_value(0.0)
        deux = always_redraw(lambda: VGroup(trait(2), chaine(c0, Q[:2], t.get_value())))
        self.add(deux)
        self.add_sound("glisse 2 6 4")
        self.play(t.animate.set_value(1.0), run_time=4.4, rate_func=DOUX)
        self.wait(0.6)

        self.next_section("Avec douze roues, les pointes deviennent nettes.")
        self.remove(deux)
        t.set_value(0.0)
        douze = always_redraw(lambda: VGroup(trait(12), chaine(c0, Q[:12], t.get_value())))
        self.add(douze)
        self.add_sound("glisse 3 8 4")
        self.play(t.animate.set_value(1.0), run_time=4.4, rate_func=DOUX)
        self.wait(0.6)

        self.next_section(r"\propriete{Un trait fermé se dessine avec des \textbf{roues} bien choisies. Plus il y en a, plus le dessin est fidèle.}")
        self.play(FadeOut(douze), FadeOut(fixe), run_time=0.6)
        signe = MathTex(r"\pi", font_size=480 * k, color=OR).move_to(ORIGIN)
        glyphe = signe[0][0]
        d0, V = transforme([glyphe.point_from_proportion(i / 640) for i in range(640)])
        V = V[:200]
        w = ValueTracker(0.0)
        T = np.linspace(0, 1, 1201)
        tout = plume(d0, V, T)

        def ecrit():
            n = max(2, int(1200 * w.get_value()) + 1)
            return VGroup(fil(tout[:n], OR, 6), chaine(d0, V, w.get_value()))
        main = always_redraw(ecrit)
        self.add(main)
        self.add_sound("souffle 3")
        depart = tout[0]
        self.play(cadre.animate.move_to(depart).set_width(l * 0.42), run_time=2.0, rate_func=DOUX)
        self.wait(1.2)

        self.next_section("Deux cents roues, et une seule plume.")
        cadre.add_updater(lambda c: c.move_to(centres(d0, V, w.get_value())[-1]))
        self.add_sound("glisse 2 7 5")
        self.play(w.animate.set_value(0.45), run_time=6.0, rate_func=linear)
        cadre.clear_updaters()
        self.play(w.animate.set_value(1.0), cadre.animate.move_to(ORIGIN).set_width(l), run_time=4.4, rate_func=DOUX)
        self.add_sound("accord 3")
        self.play(FadeOut(main), FadeIn(fil(tout, OR, 6)), run_time=0.8)

        self.next_section("Cercle, onde, musique, chaleur, dessin : la même addition partout.")
        self.wait(3.2)
