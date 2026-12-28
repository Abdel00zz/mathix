//! Loi exacte et échantillon reproductible du nombre de succès par tirage.
//! Le navigateur reçoit des effectifs cumulés, jamais la liste des expériences.
const ETAPES: usize = 32;

fn combinaisons(n: u64, k: u64) -> u64 {
    if k > n { return 0; }
    (1..=k.min(n-k)).fold(1, |v,i| v*(n+1-i)/i)
}

// Même suite pseudo-aléatoire que Figure. Une graine identique permet de comparer
// un calcul natif et une relecture hors ligne, y compris quand la graine vaut zéro.
fn suivant(etat: &mut u32) -> u32 {
    *etat = etat.wrapping_add(0x6D2B79F5);
    let a = *etat;
    let t = (a ^ (a >> 15)).wrapping_mul(a | 1);
    let t = t ^ t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
    t ^ (t >> 14)
}

/// Entrée [n, k, mode, seuil, essais, graine]. En sortie, le cardinal, les k+1
/// effectifs exacts puis au plus 32 lignes cumulées de k+1 effectifs observés.
/// Chaque ligne i couvre floor(i * essais / nombre_de_lignes) expériences.
pub fn calcule(q: &[f64]) -> Option<Vec<f64>> {
    let &[n,k,mode,seuil,essais,graine] = q else { return None };
    if !q.iter().all(|x| x.is_finite() && x.fract()==0. && *x>=0.)
        || !(1.0..=32.).contains(&n) || !(1.0..=8.).contains(&k)
        || mode>2. || (mode!=0. && k>n) || seuil>n
        || !(1.0..=250_000.).contains(&essais) || graine>u32::MAX as f64 {
        return None;
    }
    let (n,k,seuil,essais)=(n as u64,k as u64,seuil as u64,essais as usize);
    let remise=mode==0.;
    let ordres=if mode==1. { (1..=k).product() } else { 1 };
    let lignes=essais.min(ETAPES);
    let mut sortie=Vec::with_capacity(1+(k as usize+1)*(lignes+1));
    sortie.push(0.);
    for i in 0..=k {
        // Même loi pour les deux protocoles sans remise, mais dénominateurs différents.
        let cas=if remise {
            combinaisons(k,i)*seuil.pow(i as u32)*(n-seuil).pow((k-i) as u32)
        } else {
            ordres*combinaisons(seuil,i)*combinaisons(n-seuil,k-i)
        };
        sortie.push(cas as f64);
        sortie[0]+=cas as f64;
    }
    let mut etat=graine as u32;
    let mut effectifs=[0u32;9];
    let mut total=0;
    for ligne in 1..=lignes {
        let fin=ligne*essais/lignes;
        for _ in total..fin {
            let mut succes=0;
            for j in 0..k {
                let restants=if remise {n} else {n-j};
                let verts=if remise {seuil} else {seuil-succes};
                // Rejeter la dernière tranche incomplète avant réduction modulo n.
                let limite=(1u64<<32)/restants*restants;
                let mut x=suivant(&mut etat) as u64;
                while x>=limite { x=suivant(&mut etat) as u64; }
                succes+=u64::from(x%restants<verts);
            }
            effectifs[succes as usize]+=1;
        }
        sortie.extend(effectifs[..=k as usize].iter().map(|&v|v as f64));
        total=fin;
    }
    Some(sortie)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn urne_et_experiences() {
        let run=|mode| calcule(&[4.,2.,mode,2.,1001.,0.]).unwrap();
        let avec=run(0.);
        let sans=run(1.);
        let simultane=run(2.);
        assert_eq!(avec,run(0.));
        assert_eq!(avec[..4],[16.,4.,8.,4.]);
        assert_eq!(sans[..4],[12.,2.,8.,2.]);
        assert_eq!(simultane[..4],[6.,1.,4.,1.]);
        assert_eq!(sans[4..],simultane[4..]);
        for (i,row) in sans[4..].chunks_exact(3).enumerate() {
            assert_eq!(row.iter().sum::<f64>(),((i+1)*1001/32) as f64);
        }
        assert_eq!(calcule(&[4.,2.,0.,0.,1.,32.]).unwrap(),[16.,16.,0.,0.,1.,0.,0.]);
        assert_eq!(calcule(&[4.,2.,1.,4.,1.,32.]).unwrap(),[12.,0.,0.,12.,0.,0.,1.]);
    }
    #[test]
    fn entrees_bornees() {
        for q in [[2.,3.,1.,2.,100.,0.],[4.,2.,0.,5.,10.,0.],[6.,1.,0.,1.,250001.,0.],
                  [4.,2.,2.,1.,1.,f64::NAN],[1.,8.,0.,1.,1.5,12.]] {
            assert!(calcule(&q).is_none());
        }
    }
}
