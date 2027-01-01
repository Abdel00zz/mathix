#! description {Deux pièces de même rayon donnent une cardioïde. Avec des rayons différents, la roue peut revenir à sa place sans retrouver son orientation.}
class Pieces(Scene):
    def construct(self):
        O = ORIGIN
        r = 1.03
        a = ValueTracker(0)
        fixe = cadran(O, r)
        dessin = always_redraw(lambda: trace(lambda t: marque(O, r, r, t), a.get_value()))
        piece = always_redraw(lambda: roule(O, r, r, a.get_value()))
        self.next_section("Prenez deux pièces identiques. L’une roule autour de l’autre. Un tour ou deux ?")
        self.add(fixe, dessin, piece)
        question = nom("?", O, IVOIRE, 79)
        self.play(GrowFromCenter(question), run_time=0.7)
        self.wait(3.3)

        self.next_section("À mi-parcours, la flèche pointe déjà vers le bas. La pièce a fait un tour.")
        self.play(FadeOut(question), run_time=0.4)
        self.add_sound("glisse 1 5 4")
        self.play(a.animate.set_value(PI), run_time=4, rate_func=DOUX)
        self.add_sound("cloche 5")
        self.wait(0.6)

        self.next_section("Le second tour termine cette courbe en forme de cœur. On l’appelle une cardioïde.")
        self.add_sound("glisse 3 6 4")
        self.play(a.animate.set_value(TAU), run_time=4, rate_func=DOUX)
        self.add_sound("cloche 6")
        self.wait(1.0)

        self.next_section(r"\application{Les deux rayons sont égaux. Retrouvons le nombre de tours par le calcul.}")
        self.wait(3.3)
        self.next_section(r"\ligne{N=\dfrac{r}{r}+1}{Le rapport des rayons vaut un.}")
        self.add_sound("corde 3")
        self.wait(2.7)
        self.next_section(r"\resultat{=2}{La pièce mobile tourne deux fois sur elle-même.}")
        self.add_sound("accord 4")
        self.wait(3.0)

        self.next_section(r"Changeons les rayons. Le bleu mesure $3$ cm et l’orange $2$ cm.")
        self.remove(piece, dessin)
        R = 1.35
        petit = 0.9
        B = cadran(O, R)
        b = ValueTracker(0)
        autre = always_redraw(lambda: roule(O, R, petit, b.get_value()))
        lieu = orbite(O, R + petit)
        self.play(FadeOut(fixe, roule(O, r, r, TAU), trace(lambda t: marque(O, r, r, t), TAU)), FadeIn(B, lieu, autre), run_time=1.0)
        self.wait(2.0)

        self.next_section("La roue revient à sa place. Mais où pointe sa flèche ?")
        self.add_sound("glisse 2 6 5")
        self.play(b.animate.set_value(TAU), run_time=5.0, rate_func=DOUX)
        self.add_sound("goutte 5")

        self.next_section(r"\propriete{La flèche finit vers le haut. La roue a fait $2{,}5$ tours, dont un \textbf{demi-tour} final.}")
        self.wait(4.0)

