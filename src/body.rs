//! La biologie d'un composé : du calcul pur, sans acteur, sans horloge murale, sans base.
//!
//! Le temps est logique (`step`, fourni par l'environnement et porté par chaque signal) :
//! « s'activer ensemble » ne dépend donc pas de l'ordonnancement des threads.

use std::collections::{BTreeMap, HashMap, VecDeque};

use serde::{Deserialize, Serialize};

use crate::signals::{CascadeId, CompoundId, Kind, Signal};

const RECENT: usize = 32;

/// Constantes physiologiques, communes à tous les composés pour l'instant.
#[derive(Debug, Clone, Copy)]
pub struct Physiology {
    pub initial_energy: f32,
    pub max_energy: f32,
    pub food_gain: f32,
    pub danger_loss: f32,
    /// Énergie perdue à chaque pas de temps.
    pub basal_cost: f32,
    /// Coût d'une émission, multiplié par la force du signal.
    pub fire_cost: f32,
    /// Part de la force conservée à chaque saut.
    pub attenuation: f32,
    /// En dessous de cette force, un signal interne n'est pas perçu.
    pub threshold: f32,
    pub ttl: u8,
    /// Vitesse d'habituation à un stimulus neutre répété (0 à 1).
    pub habituation_rate: f32,
    /// Au-delà de ce niveau, le stimulus est ignoré.
    pub habituation_limit: f32,
    /// Part de l'habituation conservée à chaque pas sans exposition.
    pub habituation_retention: f32,
    pub hebbian_rate: f32,
    /// Part du poids d'une connexion apprise conservée à chaque pas.
    pub link_retention: f32,
    /// Une connexion apprise plus faible que ce poids disparaît.
    pub link_prune: f32,
    /// Nombre maximal de connexions apprises : elles sont en concurrence pour ces places.
    pub max_learned_links: usize,
    /// Vitesse à laquelle un signal neutre prend le sens de ce qui le suit. À 0, rien n'est associé.
    pub association_rate: f32,
    /// Part de l'odeur encore présente à l'esprit un pas plus tard.
    pub scent_retention: f32,
    /// Au-delà de cette force, un signal neutre a pris un sens : on ne s'y habitue plus.
    pub meaning: f32,
    /// Élan vers une odeur dont on attend du bien (négatif : on la fuit). À 0, savoir ne fait pas bouger.
    pub drive: f32,
    /// Part de l'énergie cédée à chaque voisin inné, à chaque pas.
    pub diffusion: f32,
}

impl Default for Physiology {
    fn default() -> Self {
        Self {
            initial_energy: 50.0,
            max_energy: 100.0,
            food_gain: 5.0,
            danger_loss: 3.0,
            basal_cost: 0.05,
            fire_cost: 0.1,
            attenuation: 0.8,
            threshold: 0.1,
            ttl: 6,
            habituation_rate: 0.35,
            habituation_limit: 0.8,
            habituation_retention: 0.99,
            hebbian_rate: 0.2,
            link_retention: 0.99,
            link_prune: 0.05,
            max_learned_links: 8,
            association_rate: 0.3,
            scent_retention: 0.5,
            meaning: 0.2,
            drive: 1.0,
            diffusion: 0.1,
        }
    }
}

impl Physiology {
    /// Effet inné d'un stimulus sur l'énergie. Tout ce qui est inconnu est neutre.
    fn valence(&self, kind: &str) -> f32 {
        match kind {
            "food" => self.food_gain,
            "danger" => -self.danger_loss,
            _ => 0.0,
        }
    }
}

/// Souvenir d'un type de signal.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    pub count: u64,
    /// Effet sur l'énergie : constaté pour « food » et « danger », attendu pour un signal neutre.
    pub strength: f32,
    /// Dernière intensité sentie directement, et quand.
    #[serde(default)]
    pub intensity: f32,
    #[serde(default)]
    pub sensed_at: u64,
    pub habituation: f32,
    pub last_seen: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Link {
    pub weight: f32,
    /// Connexion de l'anneau (innée) : ni renforcée, ni oubliée.
    pub innate: bool,
}

/// Ce que le composé demande à son enveloppe d'acteur.
#[derive(Debug)]
pub enum Effect {
    Emit {
        to: CompoundId,
        signal: Signal,
    },
    /// Pousse l'amibe dans la direction de ce composé (ou à l'opposé si la force est négative).
    Push(f32),
    /// Changement important : à sauvegarder sans attendre.
    Persist,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Body {
    pub id: CompoundId,
    /// Négative, c'est une dette : le composé se tait jusqu'à ce qu'elle soit comblée.
    ///
    /// Sans dette, le poison ne coûterait presque rien à un composé affamé, et manger de tout sans
    /// distinction serait rentable.
    pub energy: f32,
    pub clock: u64,
    /// Nombre de cascades déclenchées ; sert aussi à les numéroter.
    pub fired: u64,
    pub received: u64,
    // Tables triées : le parcours, donc la vie simulée, est reproductible.
    pub memory: BTreeMap<Kind, Trace>,
    pub links: BTreeMap<CompoundId, Link>,
    // Mémoire à très court terme : perdue au redémarrage, volontairement.
    #[serde(skip)]
    active_at: VecDeque<u64>,
    #[serde(skip)]
    heard: VecDeque<(CompoundId, u64)>,
    #[serde(skip)]
    seen: HashMap<CompoundId, Seen>,
}

/// Cascades déjà perçues d'un même émetteur : la plus récente et les 63 précédentes.
///
/// Plus ancien que la fenêtre, un signal est refusé : sous charge on perd un signal en retard,
/// mais aucune cascade ne peut repartir en boucle.
#[derive(Debug, Clone, Copy, Default)]
struct Seen {
    latest: u64,
    /// Le bit `n` est levé si la cascade `latest - n` a été perçue.
    window: u64,
}

impl Seen {
    fn is_new(&mut self, seq: u64) -> bool {
        if seq > self.latest {
            let shift = seq - self.latest;
            self.window = if shift < 64 { self.window << shift } else { 0 } | 1;
            self.latest = seq;
            return true;
        }
        let age = self.latest - seq;
        if age >= 64 || self.window & (1 << age) != 0 {
            return false;
        }
        self.window |= 1 << age;
        true
    }
}

fn remember<T>(queue: &mut VecDeque<T>, item: T) {
    if queue.len() == RECENT {
        queue.pop_front();
    }
    queue.push_back(item);
}

impl Body {
    pub fn new(id: CompoundId, physiology: &Physiology) -> Self {
        Self {
            id,
            energy: physiology.initial_energy,
            clock: 0,
            fired: 0,
            received: 0,
            memory: BTreeMap::new(),
            links: BTreeMap::new(),
            active_at: VecDeque::new(),
            heard: VecDeque::new(),
            seen: HashMap::new(),
        }
    }

    pub fn link_innate(&mut self, to: CompoundId) {
        if to != self.id {
            self.links.insert(
                to,
                Link {
                    weight: 1.0,
                    innate: true,
                },
            );
        }
    }

    /// Fait passer le temps : métabolisme et oubli.
    pub fn advance(&mut self, step: u64, p: &Physiology) {
        if step <= self.clock {
            return;
        }
        let elapsed = (step - self.clock) as f32;
        self.clock = step;
        self.energy = (self.energy - p.basal_cost * elapsed).max(-p.max_energy);
        let kept = p.link_retention.powf(elapsed);
        self.links.retain(|_, link| {
            if !link.innate {
                link.weight *= kept;
            }
            link.innate || link.weight >= p.link_prune
        });
    }

    /// Un pas de temps : métabolisme, oubli, et partage d'énergie avec les voisins de membrane.
    pub fn tick(&mut self, step: u64, p: &Physiology, effects: &mut Vec<Effect>) {
        self.advance(step, p);
        let amount = self.energy * p.diffusion;
        if amount <= 0.0 {
            return;
        }
        for (&to, _) in self.links.iter().filter(|(_, link)| link.innate) {
            self.energy -= amount;
            let signal = Signal::Nutrient { amount };
            effects.push(Effect::Emit { to, signal });
        }
    }

    pub fn receive(&mut self, signal: Signal, p: &Physiology, effects: &mut Vec<Effect>) {
        self.received += 1;
        match signal {
            Signal::External {
                kind,
                step,
                intensity,
            } => self.on_external(kind, step, intensity, p, effects),
            Signal::Nutrient { amount } => {
                self.energy = (self.energy + amount).min(p.max_energy);
            }
            Signal::Internal {
                kind,
                step,
                cascade,
                from,
                strength,
                ttl,
            } => {
                // Un signal trop faible ne compte pas comme perçu : un chemin plus fort peut encore arriver.
                if strength < p.threshold || cascade.origin == self.id {
                    return;
                }
                if !self
                    .seen
                    .entry(cascade.origin)
                    .or_default()
                    .is_new(cascade.seq)
                {
                    return;
                }
                self.advance(step, p);
                if self.energy <= 0.0 {
                    return;
                }
                // Le message d'un voisin touché suffit pour apprendre, d'autant plus qu'il arrive fort.
                self.associate(step, p.valence(&kind), strength, p);
                if self.expose(&kind, step, None, p) {
                    return;
                }
                if self.active_at.contains(&step) {
                    self.strengthen(cascade.origin, p, effects);
                } else {
                    remember(&mut self.heard, (cascade.origin, step));
                }
                if ttl > 1 {
                    self.emit(
                        kind,
                        step,
                        cascade,
                        Some(from),
                        strength,
                        ttl - 1,
                        p,
                        effects,
                    );
                }
            }
        }
    }

    fn on_external(
        &mut self,
        kind: Kind,
        step: u64,
        intensity: f32,
        p: &Physiology,
        effects: &mut Vec<Effect>,
    ) {
        self.advance(step, p);
        let valence = p.valence(&kind) * intensity;
        let was_awake = self.energy > 0.0;
        self.energy = (self.energy + valence).clamp(-p.max_energy, p.max_energy);
        let ignored = self.expose(&kind, step, Some((valence, intensity)), p);
        if self.energy <= 0.0 {
            if was_awake {
                effects.push(Effect::Persist);
            }
            return;
        }
        self.associate(step, valence, 1.0, p);
        let expected = self.memory[&kind].strength;
        let push = p.drive * expected * intensity;
        if valence == 0.0 && push != 0.0 {
            effects.push(Effect::Push(push));
        }
        if ignored || intensity < p.threshold {
            return;
        }
        if !self.active_at.contains(&step) {
            remember(&mut self.active_at, step);
        }
        let mut together = Vec::new();
        self.heard.retain(|&(origin, at)| {
            if at == step {
                together.push(origin);
            }
            at != step
        });
        for origin in together {
            self.strengthen(origin, p, effects);
        }
        self.fired += 1;
        let cascade = CascadeId {
            origin: self.id,
            seq: self.fired,
        };
        self.emit(kind, step, cascade, None, intensity, p.ttl, p, effects);
    }

    /// Met à jour le souvenir de ce signal. Renvoie `true` s'il faut l'ignorer (habituation).
    fn expose(
        &mut self,
        kind: &Kind,
        step: u64,
        sensed: Option<(f32, f32)>,
        p: &Physiology,
    ) -> bool {
        let trace = self.memory.entry(kind.clone()).or_default();
        let elapsed = step.saturating_sub(trace.last_seen) as f32;
        trace.last_seen = trace.last_seen.max(step);
        trace.count += 1;
        let innate = p.valence(kind) != 0.0;
        if let Some((effect, intensity)) = sensed {
            trace.intensity = intensity;
            trace.sensed_at = step;
            if innate {
                trace.strength += 0.2 * (effect - trace.strength);
            }
        }
        if innate || trace.strength.abs() > p.meaning {
            return false;
        }
        trace.habituation *= p.habituation_retention.powf(elapsed);
        let ignored = trace.habituation > p.habituation_limit;
        trace.habituation += p.habituation_rate * (1.0 - trace.habituation);
        ignored
    }

    /// Donne aux odeurs qui viennent d'être senties le sens de ce qui arrive maintenant.
    fn associate(&mut self, step: u64, outcome: f32, strength: f32, p: &Physiology) {
        if outcome == 0.0 || p.association_rate == 0.0 {
            return;
        }
        for (kind, trace) in &mut self.memory {
            if p.valence(kind) != 0.0 || trace.intensity == 0.0 {
                continue;
            }
            let elapsed = step.saturating_sub(trace.sensed_at) as f32;
            let presence = trace.intensity * p.scent_retention.powf(elapsed);
            trace.strength += p.association_rate * strength * presence * (outcome - trace.strength);
        }
    }

    /// « Cells that fire together wire together » : règle locale, chacun renforce son propre lien.
    fn strengthen(&mut self, with: CompoundId, p: &Physiology, effects: &mut Vec<Effect>) {
        match self.links.get_mut(&with) {
            Some(link) if link.innate => {}
            Some(link) => link.weight += p.hebbian_rate * (1.0 - link.weight),
            None => {
                if !self.make_room(p) {
                    return;
                }
                let link = Link {
                    weight: p.hebbian_rate,
                    innate: false,
                };
                self.links.insert(with, link);
                effects.push(Effect::Persist);
            }
        }
    }

    /// Libère une place si besoin, en sacrifiant la connexion apprise la plus faible.
    /// Renvoie `false` si toutes sont au moins aussi fortes qu'une connexion naissante.
    fn make_room(&mut self, p: &Physiology) -> bool {
        let learned = || self.links.iter().filter(|(_, link)| !link.innate);
        if learned().count() < p.max_learned_links {
            return true;
        }
        let weakest = learned()
            .filter(|(_, link)| link.weight < p.hebbian_rate)
            .min_by(|a, b| a.1.weight.total_cmp(&b.1.weight))
            .map(|(&id, _)| id);
        weakest.is_some_and(|id| self.links.remove(&id).is_some())
    }

    #[allow(clippy::too_many_arguments)]
    fn emit(
        &mut self,
        kind: Kind,
        step: u64,
        cascade: CascadeId,
        except: Option<CompoundId>,
        strength: f32,
        ttl: u8,
        p: &Physiology,
        effects: &mut Vec<Effect>,
    ) {
        self.energy = (self.energy - p.fire_cost * strength).max(-p.max_energy);
        for (&to, link) in &self.links {
            let strength = strength * link.weight * p.attenuation;
            if Some(to) == except || to == cascade.origin || strength < p.threshold {
                continue;
            }
            effects.push(Effect::Emit {
                to,
                signal: Signal::Internal {
                    kind: kind.clone(),
                    step,
                    cascade,
                    from: self.id,
                    strength,
                    ttl,
                },
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: fn() -> Physiology = Physiology::default;

    fn body() -> Body {
        let mut b = Body::new(CompoundId(1), &P());
        b.link_innate(CompoundId(2));
        b
    }
    fn external(kind: &str, step: u64) -> Signal {
        Signal::External {
            kind: kind.into(),
            step,
            intensity: 1.0,
        }
    }
    fn from(origin: u64, seq: u64, step: u64, ttl: u8) -> Signal {
        Signal::Internal {
            kind: "food".into(),
            step,
            cascade: CascadeId {
                origin: CompoundId(origin),
                seq,
            },
            from: CompoundId(origin),
            strength: 0.8,
            ttl,
        }
    }
    fn give(b: &mut Body, s: Signal) -> usize {
        let mut fx = vec![];
        b.receive(s, &P(), &mut fx);
        fx.iter()
            .filter(|e| matches!(e, Effect::Emit { .. }))
            .count()
    }

    #[test]
    fn food_feeds_and_danger_hurts() {
        let mut b = body();
        give(&mut b, external("food", 0));
        assert!(b.energy > 50.0);
        let before = b.energy;
        give(&mut b, external("danger", 0));
        assert!(b.energy < before);
        assert!(b.memory["food"].strength > 0.0 && b.memory["danger"].strength < 0.0);
    }

    #[test]
    fn habituates_to_neutral_only_then_recovers() {
        let mut b = body();
        assert_eq!(give(&mut b, external("light", 1)), 1);
        for step in 2..20 {
            give(&mut b, external("light", step));
        }
        assert_eq!(give(&mut b, external("light", 20)), 0);
        for step in 21..60 {
            assert_eq!(give(&mut b, external("food", step)), 1);
        }
        assert_eq!(give(&mut b, external("light", 200)), 1);
    }

    #[test]
    fn wires_with_co_active_compound_whatever_the_order() {
        let (mut a, mut b) = (body(), body());
        give(&mut a, external("food", 5));
        give(&mut a, from(9, 1, 5, 1));
        give(&mut b, from(9, 1, 5, 1));
        give(&mut b, external("food", 5));
        assert_eq!(a.links[&CompoundId(9)], b.links[&CompoundId(9)]);
    }

    #[test]
    fn does_not_wire_when_active_at_different_steps() {
        let mut b = body();
        give(&mut b, external("food", 5));
        give(&mut b, from(9, 1, 6, 1));
        give(&mut b, external("food", 7));
        assert!(!b.links.contains_key(&CompoundId(9)));
    }

    #[test]
    fn learned_links_fade_and_innate_links_stay() {
        let mut b = body();
        give(&mut b, external("food", 1));
        give(&mut b, from(9, 1, 1, 1));
        b.advance(1000, &P());
        assert_eq!(b.links.keys().copied().collect::<Vec<_>>(), [CompoundId(2)]);
    }

    #[test]
    fn learned_links_compete_for_limited_room() {
        let mut b = body();
        let max = P().max_learned_links as u64;
        give(&mut b, external("food", 1));
        for origin in 10..10 + 2 * max {
            give(&mut b, from(origin, 1, 1, 1));
        }
        assert_eq!(b.links.len() as u64, max + 1); // + le lien inné
        assert!(!b.links.contains_key(&CompoundId(10 + max)));
        // Les anciens liens ont faibli : un nouveau prend la place de l'un d'eux.
        give(&mut b, external("food", 5));
        give(&mut b, from(99, 1, 5, 1));
        assert_eq!(b.links.len() as u64, max + 1);
        assert!(b.links.contains_key(&CompoundId(99)));
    }

    fn push(b: &mut Body, kind: &str, step: u64, p: &Physiology) -> f32 {
        let mut fx = vec![];
        b.receive(external(kind, step), p, &mut fx);
        fx.iter()
            .map(|e| if let Effect::Push(f) = e { *f } else { 0.0 })
            .sum()
    }

    #[test]
    fn a_scent_takes_the_meaning_of_what_follows_it() {
        let mut b = body();
        assert_eq!(push(&mut b, "A", 1, &P()), 0.0);
        give(&mut b, external("food", 1));
        assert_eq!(push(&mut b, "B", 50, &P()), 0.0);
        give(&mut b, external("danger", 50));
        assert!(push(&mut b, "A", 100, &P()) > 0.0);
        assert!(push(&mut b, "B", 100, &P()) < 0.0);
    }

    #[test]
    fn a_neighbour_message_is_enough_to_learn() {
        let mut b = body();
        push(&mut b, "A", 1, &P());
        give(&mut b, from(9, 1, 1, 1));
        assert!(push(&mut b, "A", 2, &P()) > 0.0);
    }

    #[test]
    fn without_association_a_scent_never_pushes() {
        let p = Physiology {
            association_rate: 0.0,
            ..P()
        };
        let mut b = body();
        for step in 1..50 {
            assert_eq!(push(&mut b, "A", step, &p), 0.0);
            assert_eq!(push(&mut b, "food", step, &p), 0.0);
        }
    }

    #[test]
    fn poison_costs_a_starving_compound_as_much_as_food_gives() {
        let p = Physiology {
            food_gain: 20.0,
            danger_loss: 20.0,
            fire_cost: 0.0,
            ..P()
        };
        let mut b = body();
        b.energy = 5.0;
        push(&mut b, "danger", 0, &p);
        push(&mut b, "food", 0, &p);
        assert_eq!(b.energy, 5.0);
    }

    #[test]
    fn sharing_energy_creates_none() {
        let mut b = body();
        b.link_innate(CompoundId(3));
        let p = Physiology {
            basal_cost: 0.0,
            ..P()
        };
        let mut fx = vec![];
        b.tick(1, &p, &mut fx);
        let given: f32 = fx
            .iter()
            .map(|e| match e {
                Effect::Emit {
                    signal: Signal::Nutrient { amount },
                    ..
                } => *amount,
                _ => 0.0,
            })
            .sum();
        assert!(given > 0.0 && (b.energy + given - 50.0).abs() < 1e-3);
    }

    #[test]
    fn a_cascade_passes_once_and_stops_at_ttl() {
        let mut b = body();
        assert_eq!(give(&mut b, from(9, 1, 1, 3)), 1);
        assert_eq!(give(&mut b, from(9, 1, 1, 3)), 0);
        assert_eq!(give(&mut b, from(9, 2, 1, 1)), 0);
    }

    #[test]
    fn a_late_duplicate_is_refused_even_under_heavy_load() {
        let mut b = body();
        b.energy = 1000.0; // de quoi relayer sans s'épuiser
        for seq in 1..=1000 {
            assert_eq!(give(&mut b, from(9, seq, 1, 3)), 1);
        }
        for seq in 1..=1000 {
            assert_eq!(give(&mut b, from(9, seq, 1, 3)), 0);
        }
        // Un signal en retard mais jamais vu passe encore.
        assert_eq!(give(&mut b, from(9, 1010, 1, 3)), 1);
        assert_eq!(give(&mut b, from(9, 1005, 1, 3)), 1);
    }

    #[test]
    fn exhausted_compound_is_silent_until_fed() {
        let mut b = body();
        b.energy = 1.0;
        assert_eq!(give(&mut b, external("danger", 0)), 0);
        assert_eq!(b.energy, 1.0 - P().danger_loss);
        assert_eq!(give(&mut b, from(9, 1, 0, 3)), 0);
        assert_eq!(give(&mut b, external("food", 0)), 1);
    }
}
