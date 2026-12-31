#! type animation
#! description {Une fenêtre de largeur fixe glisse le long d’une vague sans jamais échouer. Sur la courbe de la fonction inverse, elle échoue près de zéro : il faut la rétrécir sans fin.}
from manim import *

config.frame_width = 16
config.frame_height = 6.75

BLEU, VIOLET, ORANGE, ROSE, GRIS = "#2747f5", "#7a3cff", "#ff7a1a", "#f0257a", "#7d82a8"
U = 0.92        # une unité des deux repères, la même en largeur et en hauteur
V = 1.12        # une unité de largeur, dans les bandes du bas
EPS = 0.5
HAUT = 1.15     # la plus grande largeur que montrent les bandes


class ContinuiteUniforme(MovingCameraScene):
    def construct(self):
        gauche, droite = np.array([-7.25, -0.95, 0]), np.array([1.0, -0.95, 0])
        bas = 2.12  # des repères aux bandes
        f = lambda x: 1 / x
        g = lambda x: 2 + np.sin(x)

        def place(o, x, y):
            return o + np.array([U * x, U * y, 0])

        def dans_bande(o, x, y):
            return o + np.array([U * x, V * y - bas, 0])

        def trait(points, couleur, epais, force=1):
            return VMobject(stroke_color=couleur, stroke_width=epais, stroke_opacity=force).set_points_as_corners(points)

        def arc(o, h, a, b, couleur, epais, force=1, n=60):
            return trait([place(o, a + (b - a) * k / n, h(a + (b - a) * k / n)) for k in range(n + 1)], couleur, epais, force)

        # La plus grande largeur permise en x : exacte pour l'inverse, cherchée pas à pas pour la vague.
        def permis_f(x):
            return EPS * x * x / (1 + EPS * x)

        def permis_g(x):
            t = 0.5
            while t < HAUT and abs(np.sin(x + t) - np.sin(x)) < EPS and abs(np.sin(x - t) - np.sin(x)) < EPS:
                t += 0.004
            return t

        def repere(o):
            r = VGroup()
            for a, b in [((-0.3, 0), (6.6, 0)), ((0, -0.3), (0, 4.15))]:
                r.add(Arrow(place(o, a[0], a[1]), place(o, b[0], b[1]), buff=0, color=GRIS, stroke_width=2.5, tip_length=0.15, max_tip_length_to_length_ratio=1, max_stroke_width_to_length_ratio=99))
            return r

        def bande(o):
            fond = Rectangle(width=6.4 * U, height=HAUT * V, stroke_width=0, fill_color=VIOLET, fill_opacity=0.05)
            fond.move_to(dans_bande(o, 3.2, HAUT / 2))
            sol = Line(dans_bande(o, 0, 0), dans_bande(o, 6.4, 0), color=GRIS, stroke_width=2.5)
            return VGroup(fond, sol)

        p, d, dp = ValueTracker(1.6), ValueTracker(1.1), ValueTracker(0)          # à droite : place, largeur, naissance
        q, dq, vu = ValueTracker(0.5), ValueTracker(0), ValueTracker(0)            # à gauche ; ce que la bande a déjà montré
        libre = ValueTracker(0)                                                   # 1 : la largeur suit la plus grande permise
        borne = ValueTracker(0)                                                   # le bord a, quand on ferme l'intervalle
        parcours, bandes = ValueTracker(6.4), ValueTracker(0)                     # jusqu'où la bande de droite est tracée

        # Une fenêtre : sa zone de tolérance, son cadre, la courbe qui la traverse, sa largeur sur l'axe.
        def fenetre(o, h, x, l, vie, sort, bord=0):
            y, faute, g0 = h(x), sort is not None, max(x - l, bord)
            teinte = ROSE if faute else BLEU
            v = VGroup()
            v.add(Rectangle(width=6.4 * U, height=2 * EPS * U * vie, stroke_width=0, fill_color=BLEU, fill_opacity=0.07).move_to(place(o, 3.2, y)))
            v.add(Rectangle(width=(x + l - g0) * U, height=2 * EPS * U * vie, color=teinte, stroke_width=4, fill_color=teinte, fill_opacity=0.16).move_to(place(o, (x + l + g0) / 2, y)))
            debut = max(g0, 0.0 if sort is None else sort)
            v.add(arc(o, h, debut, x + l, BLEU, 7))
            if faute:
                v.add(arc(o, h, max(0.245, x - l), sort, ROSE, 8).set_glow(0.25, 0.7))
            v.add(Line(place(o, g0, 0), place(o, x + l, 0), color=ORANGE, stroke_width=9))
            v.add(DashedLine(place(o, x, 0), place(o, x, y), color=GRIS, stroke_width=1.8, dash_length=0.07))
            v.add(Dot(place(o, x, y), radius=0.085, color=ORANGE))
            return v

        def fen_droite():
            x, vie = p.get_value(), dp.get_value()
            l = permis_f(x) * 0.985 if libre.get_value() > 0.5 else d.get_value()
            if vie <= 0:
                return VGroup()
            bord = 1 / (1 / x + EPS)
            return fenetre(droite, f, x, l * vie, vie, bord if x - l * vie < bord - 0.004 else None, borne.get_value())

        def fen_gauche():
            return fenetre(gauche, g, q.get_value(), 0.5 * dq.get_value(), dq.get_value(), None) if dq.get_value() > 0 else VGroup()

        def lien(o, permis, x, montre):
            haut = permis(x)
            if not montre or haut >= HAUT:
                return VGroup()
            return VGroup(DashedLine(place(o, x, 0), dans_bande(o, x, haut), color=VIOLET, stroke_width=2, dash_length=0.07), Dot(dans_bande(o, x, haut), radius=0.07, color=VIOLET))

        axes_d, axes_g = repere(droite), repere(gauche)
        courbe_d = arc(droite, f, 0.245, 6.4, BLEU, 4.5, 0.42, 160)
        courbe_g = arc(gauche, g, 0, 6.4, BLEU, 4.5, 0.42, 120)

        # ---- Un point, une tolérance, une largeur
        self.camera.frame.set(width=16 * 0.72).move_to([4.15, 0.75, 0])
        self.next_section(r"On fixe une tolérance $\varepsilon$ sur les hauteurs. Quelle largeur donner à la fenêtre ?")
        self.play(Create(axes_d), run_time=1)
        self.play(Create(courbe_d), run_time=1.4)
        point = Dot(place(droite, 1.6, f(1.6)), radius=0.085, color=ORANGE)
        zone = Rectangle(width=6.4 * U, height=2 * EPS * U, stroke_width=0, fill_color=BLEU, fill_opacity=0.12).move_to(place(droite, 3.2, f(1.6)))
        hauteur = BraceBetweenPoints(place(droite, 6.45, f(1.6) - EPS), place(droite, 6.45, f(1.6) + EPS), color=BLEU, buff=0.06)
        nom_h = MathTex(r"2\varepsilon", color=BLEU, font_size=36).next_to(hauteur, RIGHT, buff=0.1)
        self.play(FadeIn(point, scale=2))
        self.play(GrowFromCenter(zone), GrowFromCenter(hauteur), FadeIn(nom_h), run_time=1.2)
        self.wait(1.4)

        self.next_section(r"Trop large : la courbe sort par le haut. On réduit $\delta$ jusqu’à ce que tout rentre.")
        vue_d = always_redraw(fen_droite)
        self.add(vue_d)
        self.play(dp.animate.set_value(1), FadeOut(zone, point), run_time=1.2)
        nom_l = always_redraw(lambda: MathTex(r"2\delta", color=ORANGE, font_size=36).next_to(place(droite, p.get_value(), 0), DOWN, buff=0.16))
        self.play(FadeIn(nom_l))
        self.wait(1)
        self.play(d.animate.set_value(0.7), run_time=2.4)
        self.play(Flash(place(droite, 1.6, f(1.6)), color=ORANGE, line_length=0.18, flash_radius=0.3), run_time=0.7)
        self.wait(0.8)

        self.next_section(r"\textbf{Continuité} : en chaque point $x_0$, une largeur convient. Elle change avec le point.")
        self.play(FadeOut(hauteur, nom_h), run_time=0.5)
        d.set_value(permis_f(1.28))
        libre.set_value(1)
        self.play(p.animate.set_value(2.5), run_time=2)
        self.play(p.animate.set_value(0.75), run_time=3)
        self.play(p.animate.set_value(1.28), run_time=1.2)
        libre.set_value(0)
        self.wait(0.4)

        # ---- La même largeur partout
        self.next_section(r"Une seule largeur peut-elle servir partout ? Même $\delta$ pour $2+\sin x$, à gauche, et $1/x$, à droite.")
        self.play(FadeOut(nom_l), d.animate.set_value(0.5), run_time=0.6)
        self.play(self.camera.frame.animate.set(width=16).move_to(ORIGIN), p.animate.set_value(5.6), run_time=2.2)
        self.play(Create(axes_g), Create(courbe_g), run_time=1.4)
        vue_g = always_redraw(fen_gauche)
        self.add(vue_g)
        self.play(dq.animate.set_value(1), run_time=0.9)
        self.wait(0.6)

        # Les bandes : en violet la plus grande largeur permise, en orange la largeur choisie.
        n = 150
        table_g = [permis_g(6.4 * k / n) for k in range(n + 1)]
        limite = 2.18  # au-delà, la largeur permise dépasse la bande

        def courbe_bande_g():
            fin = max(1, int(n * vu.get_value()))
            return trait([dans_bande(gauche, 6.4 * k / n, table_g[k]) for k in range(fin + 1)], VIOLET, 5)

        def courbe_bande_d():
            a = max(0.02, parcours.get_value())
            if a >= limite:
                return VGroup()
            return trait([dans_bande(droite, a + (limite - a) * k / 70, permis_f(a + (limite - a) * k / 70)) for k in range(71)], VIOLET, 5)

        def niveau(o, l, mauvais, debut=0):
            v = VGroup(Line(dans_bande(o, debut, l), dans_bande(o, 6.4, l), color=ORANGE, stroke_width=4))
            if mauvais > debut + 0.01:
                v.add(Line(dans_bande(o, debut, l), dans_bande(o, mauvais, l), color=ROSE, stroke_width=7).set_glow(0.2, 0.6))
            return v

        def bord_faute(l):
            return (EPS * l + np.sqrt(EPS * EPS * l * l + 4 * EPS * l)) / (2 * EPS)

        def voile(x):
            return Rectangle(width=7.4, height=6.7, stroke_width=0, fill_color=BLACK, fill_opacity=0.78).move_to([x, 0, 0])

        voile_g, voile_d = voile(-4.2), voile(4.2)
        fond_g, fond_d = bande(gauche), bande(droite)
        noms = VGroup(*[MathTex(r"\delta", color=ORANGE, font_size=38).move_to(dans_bande(o, -0.28, 0.5)) for o in (gauche, droite)])
        niveau_g = niveau(gauche, 0.5, 0)
        self.next_section(r"À gauche, la fenêtre glisse sans jamais échouer. En violet, la plus grande largeur permise en $x_0$.")
        self.play(FadeIn(voile_d), FadeIn(fond_g), FadeIn(noms[0]), Create(niveau_g), run_time=0.8)
        trace_g = always_redraw(courbe_bande_g)
        lien_g = always_redraw(lambda: lien(gauche, permis_g, q.get_value(), True))
        self.add(trace_g, lien_g)
        self.bring_to_front(niveau_g)
        self.play(q.animate.set_value(5.9), vu.animate.set_value(1), run_time=6, rate_func=smooth)
        self.wait(0.6)

        self.next_section(r"À droite, près de $0$, la même fenêtre échoue.")
        niveau_d = always_redraw(lambda: niveau(droite, d.get_value(), bord_faute(d.get_value()) if p.get_value() < bord_faute(d.get_value()) and borne.get_value() == 0 else 0, borne.get_value()))
        self.play(FadeOut(voile_d), FadeIn(voile_g), FadeIn(fond_d), FadeIn(noms[1]), run_time=0.8)
        trace_d = always_redraw(courbe_bande_d)
        lien_d = always_redraw(lambda: lien(droite, permis_f, p.get_value(), True))
        self.add(trace_d, niveau_d, lien_d)
        self.play(p.animate.set_value(0.9), parcours.animate.set_value(0.9), run_time=5, rate_func=smooth)
        self.wait(1)

        self.next_section(r"On réduit $\delta$, on avance, et elle échoue encore. Cela ne s’arrête jamais.")
        for largeur, place_x, suivi in [(0.27, 0.62, 0.62), (0.14, 0.44, 0.44), (0.08, 0.32, 0.02)]:
            self.play(d.animate.set_value(largeur), noms[1].animate.move_to(dans_bande(droite, -0.28, max(largeur, 0.14))), run_time=1.1)
            self.play(p.animate.set_value(place_x), parcours.animate.set_value(suivi), run_time=1.5)
            self.wait(0.5)
        self.wait(0.6)

        # ---- Le bilan se lit dans les bandes
        self.next_section(r"À gauche, une même largeur passe sous toute la courbe violette. À droite, aucune : la courbe descend jusqu’à $0$.")
        self.play(FadeOut(voile_g), run_time=0.8)
        plancher = Rectangle(width=6.4 * U, height=0.5 * V, stroke_width=0, fill_color=ORANGE, fill_opacity=0.16).move_to(dans_bande(gauche, 3.2, 0.25))
        self.play(GrowFromEdge(plancher, DOWN), run_time=1)
        self.play(Flash(dans_bande(droite, 0.02, 0), color=ROSE, line_length=0.2, flash_radius=0.2), run_time=0.9)
        self.wait(1.6)

        self.next_section(r"\textbf{Continuité uniforme} : un seul $\delta$ sert pour tous les points $x_0$.")
        self.play(q.animate.set_value(0.5), rate_func=there_and_back, run_time=4.5)
        self.wait(0.6)

        # ---- Fermer l'intervalle
        self.next_section(r"Fermons l’intervalle en $a$. La largeur trouvée en $a$ suffit alors jusqu’au bout.")
        a = 0.7
        hors = Rectangle(width=(a - 0.03) * U, height=4.1 * U, stroke_width=0, fill_color=BLACK, fill_opacity=0.8).move_to(place(droite, (a + 0.03) / 2, 2.08))
        mur = DashedLine(place(droite, a, 4.05), dans_bande(droite, a, 0), color=VIOLET, stroke_width=3.5, dash_length=0.11)
        nom_a = MathTex("a", color=VIOLET, font_size=40).next_to(place(droite, a, 0), DR, buff=0.12)
        self.play(p.animate.set_value(a), d.animate.set_value(0.178), noms[1].animate.move_to(dans_bande(droite, -0.28, 0.19)), run_time=1.6)
        self.play(FadeIn(hors), Create(mur), FadeIn(nom_a), borne.animate.set_value(a), parcours.animate.set_value(a), run_time=1.2)
        self.play(p.animate.set_value(5.6), run_time=4.5, rate_func=smooth)
        self.wait(0.6)
        self.next_section(r"\textbf{Théorème de Heine} : une fonction continue sur un segment y est uniformément continue.")
        socle = Rectangle(width=(6.4 - a) * U, height=0.178 * V, stroke_width=0, fill_color=ORANGE, fill_opacity=0.25).move_to(dans_bande(droite, (6.4 + a) / 2, 0.089))
        self.play(GrowFromEdge(socle, DOWN), run_time=0.9)
        self.play(p.animate.set_value(a + 0.02), q.animate.set_value(0.5), run_time=3.5)
        self.wait(3)
