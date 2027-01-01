#! description {Une petite roue orange roule sur une piste bleue obtenue en déroulant le cercle fixe. Son point doré dessine deux arches.}
class Piste(MovingCameraScene):
    def construct(self):
        r = 0.95
        O = p(0, -r)
        C = O + 3 * r * UP
        fixe = cadran(O, 2 * r)
        disque = roue(C, r)
        rayons = VGroup(trait(O, O + 2 * r * UP, CIEL, 4), perle(O, GLACE),
                        nom("2r", O + p(0.47, r), CIEL), nom("r", C + p(0.36, -0.35), OR))
        marqueur = aiguille(C, DOWN, r)
        self.next_section(r"Le rayon du disque bleu vaut \textbf{deux fois} celui de la roue orange.")
        self.add(fixe, disque, marqueur)
        self.add_sound("corde 3")
        self.play(FadeIn(rayons), run_time=0.85)
        self.wait(2.65)

        self.next_section("La roue contourne le disque. Combien de tours fait-elle sur elle-même ?")
        question = nom("?", O - 0.57 * UP, OR, 94)
        self.play(FadeOut(rayons), GrowFromCenter(question), run_time=0.65)
        self.wait(2.55)

        self.next_section(r"\definition{Une roue roule \textbf{sans glisser} si les deux arcs mis en contact ont la même longueur.}")
        self.play(FadeOut(question), run_time=0.45)
        t = ValueTracker(0)
        # En contact, les arcs de même longueur s'allument sur les deux disques.
        def egaux():
            a = t.get_value()
            P = centre(O, 2 * r, r, a)
            return VGroup(roule(O, 2 * r, r, a),
                          Arc(radius=2 * r, arc_center=O, start_angle=PI / 2, angle=-a, color=GLACE, stroke_width=7),
                          Arc(radius=r, arc_center=P, start_angle=-PI / 2 - a, angle=-2 * a, color=OR, stroke_width=7),
                          perle(O + 2 * r * u(a), IVOIRE, 0.085))
        duo = always_redraw(egaux)
        self.remove(disque, marqueur)
        self.add(duo)
        cadre = self.camera.frame
        self.play(cadre.animate.scale(0.9).move_to(p(0.36, 0)), run_time=1.35, rate_func=DOUX)
        self.play(t.animate.set_value(0.83), run_time=2.7, rate_func=DOUX)
        self.wait(1.35)

        self.next_section("Déroulons le bord bleu sans changer sa longueur.")
        a = 0.46 if HAUT else 0.75
        y = -a
        courbure = ValueTracker(1)

        def bande():
            k = max(0.0001, courbure.get_value())
            return ParametricFunction(lambda s: p(2 * a * np.sin(k * s) / k, y + 2 * a * (1 - np.cos(k * s)) / k),
                                      t_range=[-PI, PI], color=CIEL, stroke_width=5)

        piste = always_redraw(bande)
        self.play(cadre.animate.scale(1 / 0.9).move_to(ORIGIN), run_time=1.35, rate_func=DOUX)
        self.remove(duo)
        self.play(FadeOut(egaux(), fixe), FadeIn(piste), run_time=0.95)
        self.add_sound("glisse 5 2 2.6")
        self.play(courbure.animate.set_value(0), run_time=2.6, rate_func=DOUX)
        self.wait(0.45)

        self.next_section(r"La piste mesure $4\pi r$. Un tour de roue couvre $2\pi r$.")
        phi = ValueTracker(0)
        def ici(z):
            return p(a * (z - TAU), 0)

        crans = VGroup(*[trait(p(i * TAU * a, y - 0.14), p(i * TAU * a, y + 0.14), CIEL, 3) for i in (-1, 0, 1)])
        un = nom(r"2\pi r", p(-PI * a, y - 0.58), CIEL)
        deux = nom(r"2\pi r", p(PI * a, y - 0.58), CIEL)
        ligne = always_redraw(lambda: mobile(ici(phi.get_value()), a, phi.get_value()))
        chemin = always_redraw(lambda: trace(lambda z: ici(z) - a * u(z), phi.get_value()))
        self.play(FadeIn(crans, un, deux), run_time=0.7)
        self.add(chemin, ligne)
        self.add_sound("cloche 3")
        self.wait(0.95)
        # Rapprocher la première arche, puis retrouver la piste au second contact.
        self.play(cadre.animate.scale(0.68).move_to(p(-PI * a, 0)), run_time=1.45, rate_func=DOUX)

        self.next_section("Suivez le point doré. Il retrouve le sol au milieu de la piste.")
        self.add_sound("glisse 2 5 4")
        self.play(phi.animate.set_value(TAU), run_time=4, rate_func=DOUX)
        self.add_sound("cloche 5")
        self.wait(0.5)

        self.next_section("Il le retrouve encore à l’arrivée. Chaque arche correspond à un tour.")
        self.add_sound("glisse 3 6 4")
        self.play(phi.animate.set_value(2 * TAU), cadre.animate.scale(1 / 0.68).move_to(ORIGIN), run_time=4, rate_func=DOUX)
        self.add_sound("cloche 6")
        self.wait(0.5)

        self.next_section(r"\propriete{Sur la piste \textbf{droite}, la roue effectue deux tours.}")
        self.add_sound("accord 4")
        self.play(FadeOut(crans), run_time=0.5)
        self.wait(4.5)

