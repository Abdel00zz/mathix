#! description {Réunion, intersection et contraire.}
class Reunion(Scene):
    def construct(self):
        self.next_section(r"Le premier dé donne six. Appelons cet événement $A$. Six cases s’allument.")
        T = [[case(place_de(i,j),0.69,GRIS,0.24) for j in range(6)] for i in range(6)]
        self.play(FadeIn(grille_des()),*[FadeIn(o) for ligne in T for o in ligne],run_time=0.9)
        for j in range(6):
            self.play(T[5][j].animate.set_fill(OR,1),run_time=0.24)
        self.wait(2.6)

        self.next_section(r"Le second dé donne six. C’est l’événement $B$. Combien de cases viennent vraiment de s’ajouter ?")
        for i in range(5):
            self.play(T[i][5].animate.set_fill(VIOLET,1),run_time=0.3)
        self.wait(3.4)

        self.next_section(r"\definition{L’intersection $A\cap B$ exige les deux événements. Ici, seul le double six convient.}")
        anneau = cercle(place_de(5,5),0.466,IVOIRE)
        self.play(Create(anneau),T[5][5].animate.set_fill(CORAIL,1),run_time=0.95)
        self.wait(4.1)

        self.next_section(r"\propriete{La réunion accepte l’un ou l’autre, ou les deux. $P(A\cup B)=P(A)+P(B)-P(A\cap B)$.}")
        self.play(*[T[i][j].animate.set_opacity(0.045) for i in range(5) for j in range(5)],run_time=1)
        self.wait(4.7)

        self.next_section(r"\application{Au moins un six occupe $6+6-1=$ \textbf{$11$ cases sur $36$}.}")
        self.play(FadeOut(anneau),*[T[i][5].animate.set_fill(OR,1) for i in range(6)],run_time=1.4)
        self.wait(3.8)

        self.next_section(r"\propriete{Le contraire regroupe les autres issues. $P(\overline E)=1-P(E)$. Aucun six occupe $25$ cases.}")
        self.play(*[T[i][j].animate.set_fill(CIEL,0.84) for i in range(5) for j in range(5)],*[T[i][j].animate.set_fill(GRIS,0.1) for i in range(6) for j in range(6) if i==5 or j==5],run_time=1.6)
        self.wait(4.5)
