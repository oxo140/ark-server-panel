//! Illustrative scenarios with explicit baselines, not fabricated measurements.
use serde_json::{Map, Value, json};
fn time(seconds: f64) -> String {
    let seconds = seconds.round().max(0.) as u64;
    format!(
        "{} h {} min {} s",
        seconds / 3600,
        seconds % 3600 / 60,
        seconds % 60
    )
}
pub fn calculate(
    v: &Map<String, Value>,
    care: f64,
    reference_hits: f64,
    reference_yield: f64,
) -> Map<String, Value> {
    let get = |k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
    let mut tips = Map::new();
    let mut add = |key: &str, fr: String, en: String, es: String| {
        tips.insert(key.into(), json!({"fr":fr,"en":en,"es":es}));
    };
    let hits = (reference_hits * get("HarvestHealthMultiplier", 1.)
        / get("PlayerHarvestingDamageMultiplier", 1.))
    .ceil()
    .max(1.);
    let resources =
        reference_yield * get("HarvestHealthMultiplier", 1.) * get("HarvestAmountMultiplier", 1.);
    for key in [
        "HarvestAmountMultiplier",
        "HarvestHealthMultiplier",
        "PlayerHarvestingDamageMultiplier",
    ] {
        add(
            key,
            format!(
                "Pioche métal légendaire · dégâts 200 %. Exemple calibrable : à ×1, référence de {reference_hits:.0} coups et {reference_yield:.0} ressources avec cette pioche → environ {hits:.0} coups et {resources:.0} ressources avec vos réglages. Les références initiales sont fictives : remplacez-les par vos mesures sur le même rocher. Les 200 % décrivent déjà les dégâts de l’outil ; la rareté n’ajoute pas un second multiplicateur. Butin, dégâts du joueur et sur-récolte peuvent modifier le résultat."
            ),
            format!(
                "Legendary metal pick · 200% damage. Calibratable example: at ×1, a baseline of {reference_hits:.0} hits and {reference_yield:.0} resources with this pick → about {hits:.0} hits and {resources:.0} resources with your settings. Initial baselines are fictional: replace them with measurements on the same rock. 200% already describes tool damage; rarity adds no second multiplier. Loot, player damage and overharvest may change results."
            ),
            format!(
                "Pico de metal legendario · daño del 200 %. Ejemplo calibrable: a ×1, una referencia de {reference_hits:.0} golpes y {reference_yield:.0} recursos con este pico → unos {hits:.0} golpes y {resources:.0} recursos con tus ajustes. Las referencias iniciales son ficticias: sustitúyelas por mediciones en la misma roca. El 200 % ya describe el daño; la rareza no añade otro multiplicador. El botín, daño del jugador y sobrerrecolección pueden cambiar el resultado."
            ),
        );
    }
    let growth = get("CropGrowthSpeedMultiplier", 1.);
    let solo = if v.get("bUseSingleplayerSettings").and_then(Value::as_bool) == Some(true) {
        4.
    } else {
        1.
    };
    let crop = time(14400. / (growth * solo));
    add(
        "CropGrowthSpeedMultiplier",
        format!(
            "Exemple : une culture qui prend 4 h à ×1 prendrait {crop} avec ces réglages (bonus solo de croissance ×{solo:.0} inclus). Eau et engrais disponibles ; même serre. Les 4 h sont une référence illustrative, pas la durée universelle de chaque plante."
        ),
        format!(
            "Example: a crop taking 4 h at ×1 would take {crop} with these settings (single-player growth bonus ×{solo:.0} included). Water and fertilizer available; same greenhouse. 4 h is an illustrative baseline, not a universal crop timer."
        ),
        format!(
            "Ejemplo: un cultivo que tarda 4 h a ×1 tardaría {crop} con estos ajustes (bonificación de crecimiento individual ×{solo:.0} incluida). Con agua y fertilizante; mismo invernadero. 4 h es una referencia ilustrativa, no un tiempo universal."
        ),
    );
    let lay = time(1200. * get("LayEggIntervalMultiplier", 1.));
    add(
        "LayEggIntervalMultiplier",
        format!(
            "Exemple de ponte non fécondée : un intervalle de référence de 20 min devient {lay}. Ce réglage multiplie l’intervalle, pas l’incubation ni le délai entre reproductions. La ponte reste aléatoire et dépend de la créature et des bonus."
        ),
        format!(
            "Unfertilized egg example: a baseline interval of 20 min becomes {lay}. This scales the laying interval, not incubation or the mating cooldown. Laying remains random and depends on species and buffs."
        ),
        format!(
            "Ejemplo de huevo no fecundado: un intervalo de referencia de 20 min pasa a {lay}. Modifica el intervalo de puesta, no la incubación ni la espera entre apareamientos. La puesta sigue siendo aleatoria y depende de la especie y las bonificaciones."
        ),
    );
    let cycle = get("DayCycleSpeedScale", 1.);
    let day = time(2400. / (cycle * get("DayTimeSpeedScale", 1.)));
    let night = time(1200. / (cycle * get("NightTimeSpeedScale", 1.)));
    let total = time(
        2400. / (cycle * get("DayTimeSpeedScale", 1.))
            + 1200. / (cycle * get("NightTimeSpeedScale", 1.)),
    );
    for key in [
        "DayCycleSpeedScale",
        "DayTimeSpeedScale",
        "NightTimeSpeedScale",
    ] {
        add(
            key,
            format!(
                "Exemple calibré sur 40 min de jour + 20 min de nuit à ×1 : jour {day}, nuit {night}, cycle total {total}. Les trois curseurs sont combinés. Référence illustrative : les durées réelles varient selon la carte ; Aberration possède un cycle particulier."
            ),
            format!(
                "Example using a baseline of 40 min day + 20 min night at ×1: day {day}, night {night}, total cycle {total}. All three sliders are combined. Illustrative baseline: actual times vary by map; Aberration has a special cycle."
            ),
            format!(
                "Ejemplo con una referencia de 40 min de día + 20 min de noche a ×1: día {day}, noche {night}, ciclo total {total}. Se combinan los tres controles. Referencia ilustrativa: los tiempos reales dependen del mapa; Aberration tiene un ciclo especial."
            ),
        );
    }
    for (key, fr, en, es, base) in [
        (
            "PlayerCharacterFoodDrainMultiplier",
            "faim",
            "hunger",
            "hambre",
            600.,
        ),
        (
            "PlayerCharacterWaterDrainMultiplier",
            "soif",
            "thirst",
            "sed",
            600.,
        ),
        (
            "PlayerCharacterStaminaDrainMultiplier",
            "endurance",
            "stamina",
            "resistencia",
            30.,
        ),
    ] {
        let result = time(base / get(key, 1.));
        let baseline = time(base);
        add(
            key,
            format!(
                "Exemple {fr} : une réserve qui s’épuiserait en {baseline} à ×1 durerait {result} dans les mêmes conditions. Référence illustrative ; course, température, équipement et actions changent la consommation réelle. Une valeur plus basse fait durer la réserve plus longtemps."
            ),
            format!(
                "{en} example: a reserve lasting {baseline} at ×1 would last {result} under the same conditions. Illustrative baseline; running, temperature, equipment and actions affect actual consumption. A lower value makes the reserve last longer."
            ),
            format!(
                "Ejemplo de {es}: una reserva que dura {baseline} a ×1 duraría {result} en las mismas condiciones. Referencia ilustrativa; correr, temperatura, equipo y acciones cambian el consumo real. Un valor menor hace durar más la reserva."
            ),
        );
    }
    let recovery = time(600. / get("PlayerCharacterHealthRecoveryMultiplier", 1.));
    add(
        "PlayerCharacterHealthRecoveryMultiplier",
        format!(
            "Exemple : récupérer 100 PV en 10 min à ×1 demanderait {recovery}. Même état du joueur et nourriture disponible. Référence illustrative ; blessures, faim et effets actifs peuvent empêcher ou modifier la régénération."
        ),
        format!(
            "Example: recovering 100 HP in 10 min at ×1 would take {recovery}. Same player condition and food available. Illustrative baseline; injuries, hunger and active effects can prevent or change regeneration."
        ),
        format!(
            "Ejemplo: recuperar 100 PV en 10 min a ×1 tardaría {recovery}. Mismo estado del jugador y comida disponible. Referencia ilustrativa; heridas, hambre y efectos activos pueden impedir o modificar la regeneración."
        ),
    );
    let weight = 10. * get("PerLevelStatsMultiplier_Player[7]", 1.);
    add(
        "PerLevelStatsMultiplier_Player[7]",
        format!(
            "Exemple joueur : +{weight:.1} de capacité de poids par point investi, pour une base de +10 à ×1. Avec 100 de capacité initiale et 5 points : {:.1}. Ne réduit pas le poids des objets et ne modifie pas les dinos.",
            100. + 5. * weight
        ),
        format!(
            "Player example: +{weight:.1} weight capacity per invested point, using a base gain of +10 at ×1. Starting with 100 capacity and adding 5 points: {:.1}. Does not reduce item weight or affect dinos.",
            100. + 5. * weight
        ),
        format!(
            "Ejemplo de jugador: +{weight:.1} de capacidad de peso por punto invertido, con una base de +10 a ×1. Con 100 de capacidad inicial y 5 puntos: {:.1}. No reduce el peso de los objetos ni modifica los dinos.",
            100. + 5. * weight
        ),
    );
    let carry = v.get("AllowFlyerCarryPvE").and_then(Value::as_bool) == Some(true);
    add("AllowFlyerCarryPvE",if carry{"Exemple : un Argentavis peut saisir une créature compatible en PvE. Les limites de taille, d’espèce et de poids restent applicables."}else{"Exemple : le transport de créatures par les volants est bloqué en PvE par ce réglage ; cocher la case l’autorise pour les créatures compatibles."}.into(),if carry{"Example: an Argentavis can pick up an eligible creature in PvE. Species, size and weight restrictions still apply."}else{"Example: this setting blocks flyers from carrying creatures in PvE; enable it to allow eligible creatures."}.into(),if carry{"Ejemplo: un Argentavis puede recoger una criatura compatible en PvE. Se mantienen los límites de especie, tamaño y peso."}else{"Ejemplo: este ajuste bloquea el transporte de criaturas por voladores en PvE; actívalo para permitir criaturas compatibles."}.into());
    let stack = get("ItemStackSizeMultiplier", 1.);
    let capacity = (100. * stack).floor().max(1.);
    let slots = (1000. / capacity).ceil();
    add(
        "ItemStackSizeMultiplier",
        format!(
            "Exemple pour un objet empilable par 100 à ×1 : pile maximale ≈ {capacity:.0} ; 1 000 objets occupent environ {slots:.0} emplacements. Le poids total ne change pas. Les objets non empilables et les limites spécifiques ou imposées par un mod peuvent ignorer ce réglage."
        ),
        format!(
            "Example for an item stacking to 100 at ×1: maximum stack ≈ {capacity:.0}; 1,000 items use about {slots:.0} slots. Total weight is unchanged. Non-stackable items and item-specific or mod overrides may ignore this setting."
        ),
        format!(
            "Ejemplo de un objeto apilable de 100 en 100 a ×1: pila máxima ≈ {capacity:.0}; 1.000 objetos ocupan unos {slots:.0} espacios. El peso total no cambia. Los objetos no apilables y los límites específicos o de mods pueden ignorar este ajuste."
        ),
    );
    let grace = get("BabyCuddleGracePeriodMultiplier", 1.);
    let grace_time = time(1800. * grace);
    add(
        "BabyCuddleGracePeriodMultiplier",
        format!(
            "Rex : soin demandé toutes les {} avec vos réglages. Exemple de grâce : une tolérance native de 30 min deviendrait {grace_time} à ×{grace:.1}. Les 30 min sont illustratives, pas une tolérance Rex garantie. Ce curseur n’ajoute aucun soin et ne repousse pas l’âge adulte : il ne garantit pas 100 %.",
            time(care)
        ),
        format!(
            "Rex: care requested every {} with your settings. Grace example: a native tolerance of 30 min would become {grace_time} at ×{grace:.1}. 30 min is illustrative, not a guaranteed Rex grace period. This adds no care interactions and does not delay adulthood: it cannot guarantee 100%.",
            time(care)
        ),
        format!(
            "Rex: solicita cuidados cada {} con tus ajustes. Ejemplo de gracia: una tolerancia nativa de 30 min pasaría a {grace_time} a ×{grace:.1}. Los 30 min son ilustrativos, no una tolerancia Rex garantizada. No añade cuidados ni retrasa la madurez: no garantiza el 100 %.",
            time(care)
        ),
    );
    let loss = get("BabyCuddleLoseImprintQualitySpeedMultiplier", 1.);
    let after = (80. - 5. * loss).max(0.);
    add(
        "BabyCuddleLoseImprintQualitySpeedMultiplier",
        format!(
            "Exemple Rex après la grâce : si la perte native était de 0,5 point d’imprégnation/min, elle serait de {:.2} point/min. Avec 80 % au départ et 10 min de retard pénalisé : ≈ {after:.1} %. Scénario illustratif, pas une mesure du taux natif du Rex. Ce réglage change la vitesse de perte, pas le gain par soin.",
            0.5 * loss
        ),
        format!(
            "Rex example after grace expires: if the native loss were 0.5 imprint percentage points/min, it would become {:.2} points/min. Starting at 80% with 10 min of penalized delay: ≈ {after:.1}%. Illustrative scenario, not a measured native Rex loss rate. This changes loss speed, not gain per care.",
            0.5 * loss
        ),
        format!(
            "Ejemplo Rex tras la gracia: si la pérdida nativa fuera de 0,5 puntos de impronta/min, sería de {:.2} puntos/min. Empezando al 80 % y con 10 min de retraso penalizado: ≈ {after:.1} %. Escenario ilustrativo, no una medición de la tasa nativa del Rex. Cambia la pérdida, no la ganancia por cuidado.",
            0.5 * loss
        ),
    );
    let bonus = 20. * get("BabyImprintingStatScaleMultiplier", 1.);
    add(
        "BabyImprintingStatScaleMultiplier",
        format!(
            "Rex à 100 % d’imprégnation : pour une statistique qui reçoit normalement +20 %, le bonus devient +{bonus:.1} %. Exemple : 1 000 PV → {:.0} PV. Toutes les statistiques ne bénéficient pas de ce bonus ; bonus du cavalier non inclus. Atteindre 100 % dépend toujours du nombre et de l’intervalle des soins.",
            1000. * (1. + bonus / 100.)
        ),
        format!(
            "Rex at 100% imprint: for a stat normally receiving +20%, the bonus becomes +{bonus:.1}%. Example: 1,000 HP → {:.0} HP. Not all stats receive this bonus; rider bonus excluded. Reaching 100% still depends on care count and intervals.",
            1000. * (1. + bonus / 100.)
        ),
        format!(
            "Rex con 100 % de impronta: para una estadística que normalmente recibe +20 %, la bonificación pasa a +{bonus:.1} %. Ejemplo: 1.000 PV → {:.0} PV. No todas las estadísticas reciben el bono; no incluye el del jinete. Alcanzar el 100 % sigue dependiendo del número e intervalo de cuidados.",
            1000. * (1. + bonus / 100.)
        ),
    );
    let respawn = time(1200. * get("ResourcesRespawnPeriodMultiplier", 1.));
    add(
        "ResourcesRespawnPeriodMultiplier",
        format!(
            "Exemple : un rocher qui réapparaît après 20 min à ×1 réapparaîtrait après {respawn}, si rien ne bloque sa réapparition. Référence illustrative ; proximité des joueurs, structures et règles de la carte restent prioritaires."
        ),
        format!(
            "Example: a rock respawning after 20 min at ×1 would respawn after {respawn}, if nothing blocks it. Illustrative baseline; players, structures and map rules can still prevent respawning."
        ),
        format!(
            "Ejemplo: una roca que reaparece tras 20 min a ×1 reaparecería tras {respawn}, si nada lo impide. Referencia ilustrativa; jugadores, estructuras y reglas del mapa pueden impedir la reaparición."
        ),
    );
    let dino = get("DinoHarvestingDamageMultiplier", 3.2);
    let hits = (10. * 3.2 / dino).ceil().max(1.);
    add(
        "DinoHarvestingDamageMultiplier",
        format!(
            "Exemple Ankylosaure, même rocher et mêmes dégâts : une référence de 10 coups avec la valeur native 3,2 devient ≈ {hits:.0} coups avec {dino:.1}. Exemple relatif : le résultat réel dépend des dégâts du dino, du rocher et de la résistance des ressources ; ce curseur ne garantit pas un nombre fixe de minerais."
        ),
        format!(
            "Ankylosaurus example, same rock and melee damage: a baseline of 10 hits at the native setting 3.2 becomes ≈ {hits:.0} hits at {dino:.1}. Relative example: actual results depend on dino damage, rock and resource health; this does not guarantee a fixed ore count."
        ),
        format!(
            "Ejemplo de Anquilosaurio, misma roca y daño: una referencia de 10 golpes con el valor nativo 3,2 pasa a ≈ {hits:.0} golpes con {dino:.1}. Ejemplo relativo: depende del daño del dino, roca y resistencia de recursos; no garantiza una cantidad fija de mineral."
        ),
    );
    for (key, fr, en, es) in [
        (
            "SupplyCrateLootQualityMultiplier",
            "caisse de butin",
            "loot crate",
            "caja de botín",
        ),
        ("FishingLootQualityMultiplier", "pêche", "fishing", "pesca"),
    ] {
        let quality = get(key, 1.);
        add(
            key,
            format!(
                "Exemple {fr} : ×{quality:.1} sur le facteur de qualité du tirage. ×2 ne garantit ni une pioche à 200 % ni un objet légendaire : tables de butin, plafonds et hasard restent actifs. Ce curseur n’augmente pas directement le nombre d’objets."
            ),
            format!(
                "{en} example: ×{quality:.1} on the quality-roll factor. ×2 guarantees neither a 200% pick nor a legendary item: loot tables, caps and randomness still apply. This slider does not directly increase item count."
            ),
            format!(
                "Ejemplo de {es}: ×{quality:.1} sobre el factor de calidad de la tirada. ×2 no garantiza ni un pico al 200 % ni un objeto legendario: tablas, límites y azar siguen activos. No aumenta directamente la cantidad de objetos."
            ),
        );
    }
    tips
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combined_day_sliders_and_fractional_stacks_have_concrete_examples() {
        let v=serde_json::from_value(json!({"DayCycleSpeedScale":0.5,"DayTimeSpeedScale":2,"NightTimeSpeedScale":2,"ItemStackSizeMultiplier":0.5})).unwrap();
        let tips = calculate(&v, 28800., 10., 100.);
        assert!(
            tips["DayCycleSpeedScale"]["en"]
                .as_str()
                .unwrap()
                .contains("total cycle 1 h 0 min 0 s")
        );
        assert!(
            tips["ItemStackSizeMultiplier"]["en"]
                .as_str()
                .unwrap()
                .contains("1,000 items use about 20 slots")
        );
        for value in tips.values() {
            for language in ["fr", "en", "es"] {
                assert!(!value[language].as_str().unwrap().is_empty());
            }
        }
    }
    #[test]
    fn care_grace_does_not_change_the_adulthood_or_care_interval_example() {
        let v=serde_json::from_value(json!({"BabyCuddleGracePeriodMultiplier":2,"BabyCuddleLoseImprintQualitySpeedMultiplier":2,"CropGrowthSpeedMultiplier":4})).unwrap();
        let tips = calculate(&v, 3600., 10., 100.);
        assert!(
            tips["BabyCuddleGracePeriodMultiplier"]["en"]
                .as_str()
                .unwrap()
                .contains("become 1 h 0 min 0 s")
        );
        assert!(
            tips["BabyCuddleGracePeriodMultiplier"]["en"]
                .as_str()
                .unwrap()
                .contains("does not delay adulthood")
        );
        assert!(
            tips["BabyCuddleLoseImprintQualitySpeedMultiplier"]["en"]
                .as_str()
                .unwrap()
                .contains("70.0%")
        );
        assert!(
            tips["CropGrowthSpeedMultiplier"]["en"]
                .as_str()
                .unwrap()
                .contains("would take 1 h 0 min 0 s")
        );
    }
    #[test]
    fn two_hundred_percent_pick_uses_measurements_for_that_tool_once() {
        let v = serde_json::from_value(
            json!({"HarvestAmountMultiplier":0.6,"HarvestHealthMultiplier":2}),
        )
        .unwrap();
        let tips = calculate(&v, 28800., 10., 100.);
        let text = tips["HarvestAmountMultiplier"]["en"].as_str().unwrap();
        assert!(text.contains("200% damage"));
        assert!(text.contains("20 hits and 120 resources"));
        assert!(text.contains("Initial baselines are fictional"));
    }
}
