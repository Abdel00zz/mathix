#! description {La page de titre d'un livre de 1545, avec le portrait de Cardan. Elle glisse à droite, et son problème s'écrit : deux nombres de somme 10 et de produit 40. Ses deux réponses deviennent deux points d'un plan. Ce plan reste à gauche, et trois images passent à droite : une antenne de téléphone, un cerveau vu par IRM, la centrale Noor.}
class Histoire(Scene):
    """Un récit, sans question : d'un nombre jugé inutile aux techniques d'aujourd'hui. Les mots restent sous l'image."""

    def construct(self):
        X = 0 if HAUT else min(0.22 * LARGE, 4.4)
        A = p(0, -2.0) if HAUT else p(-X, 0.05)  # à gauche, ce qui se calcule
        B = p(0, 1.9) if HAUT else p(X, 0.05)  # à droite, ce qui se voit
        H = 3.9 if HAUT else 6.5
        LENT, VIF = rate_functions.ease_in_out_cubic, rate_functions.ease_out_cubic

        def image(fichier, h, ici):
            f = ImageMobject(fichier)
            f.height = h
            return f.move_to(ici)

        def ecrit(tex, ici, taille=54, couleur=IVOIRE):
            return MathTex(tex, font_size=taille, color=couleur).move_to(ici)

        def approche(f, v=0.011):
            # Le regard ne se fige jamais sur une photo : il s'en approche, très lentement.
            return f.add_updater(lambda m, dt: m.scale(1 + v * dt))

        def sors(*objets, sens=LEFT, duree=0.6):
            return [FadeOut(o, shift=0.9 * sens, scale=0.94, run_time=duree, rate_func=rate_functions.ease_in_cubic) for o in objets]

        self.next_section("En 1545, l’Italien Jérôme Cardan publie un grand livre d’algèbre.")
        # Le regard part du portrait, puis découvre le livre entier.
        loin = 3.0 * H if HAUT else 1.56 * LARGE
        livre = image("livre.webp", loin, p(0, 0.035 * loin))
        self.add_sound("souffle 2")
        self.play(FadeIn(livre), run_time=0.9)
        self.play(livre.animate.scale(H / loin).move_to(B if HAUT else ORIGIN), run_time=2.7, rate_func=LENT)
        self.wait(0.6)

        self.next_section("Il y cherche deux nombres de somme $10$ et de produit $40$.")
        probleme = VGroup(ecrit("x+y=10", A + p(0, 0.55), 66), ecrit(r"x\,y=40", A + p(0, -0.55), 66))
        self.play(livre.animate.scale(0.96).move_to(B).rotate(-2.5 * D), run_time=1.3, rate_func=LENT)
        self.add_sound("corde 3")
        self.play(FadeIn(probleme[0], shift=0.3 * RIGHT), run_time=0.6, rate_func=VIF)
        self.add_sound("corde 5")
        self.play(FadeIn(probleme[1], shift=0.3 * RIGHT), run_time=0.6, rate_func=VIF)
        self.wait(1.4)

        self.next_section(r"Aucun réel ne convient. Il écrit pourtant, à sa façon : $5+\sqrt{-15}$ et $5-\sqrt{-15}$.")
        racine = r"\textcolor{%s}{\sqrt{-15}}" % MAUVE
        nombres = VGroup(ecrit("5+" + racine, A + p(0, 0.35), 64), ecrit("5-" + racine, A + p(0, -0.95), 64))
        petit = VGroup(ecrit("x+y=10", A + p(-1.35, 2.15), 40, GRIS), ecrit(r"x\,y=40", A + p(1.35, 2.15), 40, GRIS))
        self.play(ReplacementTransform(probleme, petit), run_time=0.9, rate_func=LENT)
        self.add_sound("cloche 3")
        self.play(FadeIn(nombres[0], shift=0.25 * UP), run_time=0.6, rate_func=VIF)
        self.add_sound("cloche 5")
        self.play(FadeIn(nombres[1], shift=0.25 * UP), run_time=0.6, rate_func=VIF)
        self.wait(2.0)

        self.next_section("Le compte est bon ! Mais il juge son idée « aussi subtile qu’inutile ».")
        juste = VGroup(ecrit("x+y=10", A + p(-1.35, 2.15), 40, OR), ecrit(r"x\,y=40", A + p(1.35, 2.15), 40, OR))
        self.add_sound("accord 4")
        self.play(ReplacementTransform(petit, juste), run_time=0.6)
        self.wait(1.3)
        self.add_sound("grave")
        self.play(livre.animate.set_opacity(0.35), nombres.animate.set_opacity(0.4), juste.animate.set_opacity(0.4), run_time=1.2, rate_func=DOUX)
        self.wait(0.9)

        self.next_section("Près de trois siècles plus tard, tout s’éclaire : ces nombres sont les points d’un plan.")
        # Les deux nombres eux-mêmes deviennent deux points : le livre s'éloigne, le plan s'ouvre.
        U = 0.4 if HAUT else 0.58
        O = p(-1.2, 0) if HAUT else p(-1.6, 0)
        plan = feuille(O, -3.4, 8.4, -5.2, 5.2, U)
        M, N = O + U * p(5, np.sqrt(15)), O + U * p(5, -np.sqrt(15))
        deux = VGroup(point(M, MAUVE, 0.12), point(N, MAUVE, 0.12))
        noms = VGroup(nom(r"5+\sqrt{-15}", MAUVE, M + p(1.25, 0.1)), nom(r"5-\sqrt{-15}", MAUVE, N + p(1.25, -0.1)))
        self.add_sound("glisse 1 5 1.6")
        # Chaque écriture voyage en se resserrant, et s'allume en un point.
        vers = [n.animate.scale(0.14).move_to(q).set_opacity(1) for n, q in zip(nombres, (M, N))]
        self.play(FadeOut(livre, shift=1.6 * RIGHT, scale=0.8), FadeOut(juste), FadeIn(plan, scale=0.9), *vers, run_time=1.1, rate_func=LENT)
        self.play(FadeOut(nombres), *[FadeIn(d, scale=0.3) for d in deux], run_time=0.3, rate_func=VIF)
        self.add_sound("accord 5")
        v = ValueTracker(0.02)
        bras2 = always_redraw(lambda: VGroup(*[fleche(O, O + v.get_value() * (Q - O), CIEL, FORT) for Q in (M, N)]))
        self.add(bras2)
        self.play(v.animate.set_value(1), FadeIn(noms, shift=0.2 * RIGHT), run_time=0.8, rate_func=VIF)
        self.wait(2.1)

        self.next_section("Entre un téléphone et son antenne, un message voyage comme une suite de ces points.")
        # Seize points, une grille : chaque point porte quatre bits. La flèche saute de l'un à l'autre, comme le signal.
        c = 0.52 if HAUT else 0.72
        plan2 = feuille(A, -2.1, 2.1, -2.1, 2.1, 0.62 if HAUT else 1.0, pas=1.0)
        grille = [A + c * p(i, j) * (0.62 if HAUT else 0.8) for i in (-3, -1, 1, 3) for j in (-3, -1, 1, 3)]
        astres = VGroup(*[point(q, GRIS, 0.07) for q in grille])
        antenne = approche(image("antenne.webp", 0.96 * H, B + p(0 if HAUT else 0.35, 0)))
        self.add_sound("glisse 5 3 1")
        # Les flèches rentrent dans l'origine, puis le plan glisse d'une pièce : les deux origines ne se quittent pas.
        self.play(v.animate.set_value(0.02), FadeOut(noms), run_time=0.5, rate_func=LENT)
        self.remove(bras2)
        self.play(FadeOut(plan, shift=A - O), FadeIn(plan2, shift=A - O), ReplacementTransform(deux, VGroup(astres[15], astres[12])), FadeIn(antenne, shift=1.4 * LEFT, scale=1.08), run_time=1.1, rate_func=LENT)
        self.play(LaggedStart(*[FadeIn(a, scale=0.2) for i, a in enumerate(astres) if i not in (12, 15)], lag_ratio=0.06), run_time=0.7)
        suite = [15, 6, 8, 1, 13]
        vif = VGroup(fleche(A, grille[15], CIEL, FORT), point(grille[15], OR, 0.13))
        self.add(vif)
        for n, i in enumerate(suite):
            self.add_sound("goutte %d" % [5, 3, 6, 2, 7][n])
            self.remove(vif)
            vif = VGroup(fleche(A, grille[i], CIEL, FORT), point(grille[i], OR, 0.13))
            self.add(vif)
            self.wait(0.42)

        self.next_section("Un appareil d’IRM capte, lui aussi, des nombres complexes. Il en tire une image.")
        # Le signal tourne en s'éteignant : une spirale dans le même plan.
        R = 1.25 if HAUT else 2.05
        t = ValueTracker(0.0)
        bout = lambda s: polaire(R * np.exp(-0.12 * s), 1.0 + 1.0 * s, A)
        antenne.clear_updaters()
        irm = approche(image("irm.webp", 0.92 * H, B))
        self.add_sound("souffle 4")
        self.play(FadeOut(astres), FadeOut(vif), *sors(antenne), FadeIn(irm, shift=1.2 * LEFT, scale=1.06), run_time=1.0, rate_func=LENT)
        trace = always_redraw(lambda: VMobject(stroke_color=MAUVE, stroke_width=TRAIT, fill_opacity=0).set_points_smoothly([bout(0.25 * i * t.get_value() / max(1, int(4 * t.get_value()) + 1) * 4) for i in range(int(4 * t.get_value()) + 2)]) if t.get_value() > 0.1 else VGroup())
        bras = always_redraw(lambda: VGroup(fleche(A, bout(t.get_value()), CIEL, FORT), point(bout(t.get_value()), OR, 0.13)))
        self.add(trace, bras)
        self.add_sound("glisse 6 2 2.6")
        self.play(t.animate.set_value(11.4), run_time=2.7, rate_func=rate_functions.linear)
        self.wait(0.5)

        self.next_section("Avec eux, les ingénieurs calculent le courant alternatif, comme celui de la centrale Noor.")
        # La même flèche tourne ; sa hauteur, portée dans le ciel de Ouarzazate, dessine le courant.
        r = 0.72 if HAUT else 1.0
        C = p(-2.7, -1.6) if HAUT else p(-X - 1.0, 0.95)
        D0, L = C + p(1.45 * r, 0), (4.1 if HAUT else 2 * X + 1.3)
        irm.clear_updaters()
        noor = approche(image("noor.webp", 3.3 if HAUT else 6.1, p(0, 1.5) if HAUT else p(0.28 * X, -0.35)))
        w = ValueTracker(0.0)
        self.add_sound("souffle 3")
        self.play(FadeOut(plan2), FadeOut(trace), FadeOut(bras), *sors(irm), FadeIn(noor, scale=1.1), run_time=1.1, rate_func=LENT)
        cercle = Circle(radius=r, color=GRIS, stroke_width=CONSTRUIT).move_to(C)
        hauteur = lambda s: r * np.sin(s)
        onde = lambda v: VMobject(stroke_color=OR, stroke_width=FORT, fill_opacity=0).set_points_smoothly([D0 + p(L * i / 70, hauteur(v - 2.2 * L * i / 70 / r * 0.62)) for i in range(71) if 2.2 * L * i / 70 / r * 0.62 <= v])
        vivant = always_redraw(lambda: VGroup(onde(max(0.3, w.get_value())), segment(polaire(r, w.get_value(), C), D0 + p(0, hauteur(w.get_value())), GRIS, GUIDE), fleche(C, polaire(r, w.get_value(), C), CIEL, FORT), point(polaire(r, w.get_value(), C), OR, 0.12)))
        self.play(FadeIn(cercle), FadeIn(vivant), run_time=0.4)
        self.add_sound("glisse 2 6 3")
        self.play(w.animate.set_value(14.0), run_time=3.2, rate_func=rate_functions.linear)

        self.next_section("Tout repose sur un seul nombre, de carré $-1$. Un triangle va nous aider à le trouver.")
        vivant.clear_updaters()
        noor.clear_updaters()
        self.play(FadeOut(noor, scale=1.15), FadeOut(vivant), FadeOut(cercle, scale=0.1), run_time=0.9, rate_func=LENT)
        self.add_sound("cloche 6")
        self.play(FadeIn(VGroup(mystere(OR, p(-1.55, 0), 130), ecrit("2", p(-0.75, 0.85), 60), ecrit("=-1", p(0.95, 0), 110)), scale=0.9), run_time=0.9, rate_func=VIF)
        self.wait(2.2)
