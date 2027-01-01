#! description {D’une poignée à une variable aléatoire.}
class Loi(Scene):
    def construct(self):
        self.next_section(r"Reprenons nos dix poignées équiprobables. Combien de rouges voyez-vous dans chacune ?")
        couples = [(i,j) for i in range(5) for j in range(i+1,5)]
        T = [paire(i,j,p(1.32*(n%5-2),2.32-0.94*int(n/5)),0.245) for n,(i,j) in enumerate(couples)]
        self.play(FadeIn(VGroup(*T),lag_ratio=0.12),run_time=1.8)
        self.wait(3.1)

        self.next_section(r"\definition{Une variable aléatoire associe un nombre à chaque issue. Ici, $X$ compte les rouges.}")
        self.play(FadeIn(segment(p(-3,-2.31),p(3,-2.31),GRIS,CONSTRUIT)),*[FadeIn(nom(str(i),IVOIRE,p((i-1)*2.35,-2.77),39)) for i in range(3)],run_time=1)
        self.wait(4.6)

        self.next_section(r"Seule la paire de bleues donne zéro rouge.")
        def arrivee(n,k):
            return p((n-1)*2.35,-1.93+0.538*k)
        self.play(T[9].animate.move_to(arrivee(0,0)),run_time=1.65,rate_func=DOUX)
        self.wait(2.8)

        self.next_section(r"Six poignées mélangent les couleurs. Elles donnent toutes $X=1$.")
        for k,n in enumerate([2,3,5,6,7,8]):
            self.play(T[n].animate.move_to(arrivee(1,k)),run_time=0.56,rate_func=DOUX)
        self.wait(1.9)

        self.next_section(r"Les trois paires restantes donnent deux rouges.")
        for k,n in enumerate([0,1,4]):
            self.play(T[n].animate.move_to(arrivee(2,k)),run_time=0.79,rate_func=DOUX)
        self.wait(2.3)

        self.next_section(r"\definition{La loi de $X$ associe à chaque valeur sa probabilité. Ici, $\dfrac1{10}+\dfrac6{10}+\dfrac3{10}=1$.}")
        for i,h in enumerate([1,6,3]):
            self.play(FadeIn(barre(p(2.35*(i-1),-2.28),1.36,h*0.538+0.14,GRIS,0.23)),FadeIn(nom([r"\frac1{10}",r"\frac6{10}",r"\frac3{10}"][i],OR,p(2.35*(i-1),-1.52+0.538*h),43)),run_time=0.75)
        self.wait(3.8)
