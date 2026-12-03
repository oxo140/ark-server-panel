//! Vanilla Rex coefficients from cadon/ARKStatsExtractor values/values.json,
//! Rex_Character_BP: [base, wild increase, domestic increase, add, affinity].
//! Rates below multiply the configured INI value, not its official default twice.
use serde_json::{Map, Value, json};
fn tip(out: &mut Map<String, Value>, key: &str, texts: [String; 3]) {
    out.insert(
        key.into(),
        json!({"fr":texts[0],"en":texts[1],"es":texts[2]}),
    );
}
pub fn calculate(v: &Map<String, Value>, refs: &Value) -> Map<String, Value> {
    let get = |key: &str, default: f64| v.get(key).and_then(Value::as_f64).unwrap_or(default);
    let mult = |key: &str, default: f64| {
        let n = get(key, default);
        if n == 0. { 1. } else { n }
    };
    let reference = |key: &str, default: f64| {
        refs[key]
            .as_f64()
            .filter(|n| n.is_finite() && *n > 0. && *n <= 1_000_000.)
            .unwrap_or(default)
    };
    let speed = v.get("bAllowSpeedLeveling").and_then(Value::as_bool) == Some(true);
    let solo = v.get("bUseSingleplayerSettings").and_then(Value::as_bool) == Some(true);
    let mut out = Map::new();
    // Survivor gains use absolute points, except percentage stats (percentage points).
    for (index, names, base, start, percent) in [
        (0, ["santé", "health", "salud"], 10., 100., false),
        (1, ["endurance", "stamina", "resistencia"], 10., 100., false),
        (3, ["oxygène", "oxygen", "oxígeno"], 20., 100., false),
        (4, ["nourriture", "food", "comida"], 10., 100., false),
        (5, ["eau", "water", "agua"], 10., 100., false),
        (
            7,
            ["capacité de poids", "weight capacity", "capacidad de peso"],
            10.,
            100.,
            false,
        ),
        (
            8,
            ["dégâts de mêlée", "melee damage", "daño cuerpo a cuerpo"],
            5.,
            100.,
            true,
        ),
        (
            9,
            ["vitesse", "movement speed", "velocidad"],
            1.5,
            100.,
            true,
        ),
        (10, ["fortitude", "fortitude", "fortaleza"], 2., 0., false),
        (
            11,
            [
                "compétence artisanale",
                "crafting skill",
                "habilidad de fabricación",
            ],
            10.,
            100.,
            true,
        ),
    ] {
        let key = format!("PerLevelStatsMultiplier_Player[{index}]");
        let gain = base * mult(&key, 1.);
        let end = start + 5. * gain;
        let units = if percent {
            [
                "points de pourcentage",
                "percentage points",
                "puntos porcentuales",
            ]
        } else {
            ["points", "points", "puntos"]
        };
        let symbol = if percent { " %" } else { "" };
        let mut texts = [
            format!(
                "Joueur — {} : +{gain:.2} {} par point investi (base +{base:.2} à ×1). Exemple avec 5 points : {start:.2}{symbol} → {end:.2}{symbol}.",
                names[0], units[0]
            ),
            format!(
                "Player — {}: +{gain:.2} {} per invested level (base +{base:.2} at ×1). Example with 5 levels: {start:.2}{symbol} → {end:.2}{symbol}.",
                names[1], units[1]
            ),
            format!(
                "Jugador — {}: +{gain:.2} {} por nivel invertido (base +{base:.2} a ×1). Ejemplo con 5 niveles: {start:.2}{symbol} → {end:.2}{symbol}.",
                names[2], units[2]
            ),
        ];
        let extra = match index {
            9 => {
                if speed {
                    [
                        " Vitesse autorisée dans les réglages ASA.",
                        " Speed leveling enabled in ASA settings.",
                        " Aumento de velocidad activado en ASA.",
                    ]
                } else {
                    [
                        " Gain théorique : activez la progression en vitesse pour pouvoir investir ces points dans ASA.",
                        " Theoretical gain: enable speed leveling to invest these points in ASA.",
                        " Ganancia teórica: activa el aumento de velocidad para invertir estos puntos en ASA.",
                    ]
                }
            }
            10 => [
                " La fortitude aide contre le climat et la torpeur ; +4 ne signifie pas 4 % de dégâts en moins.",
                " Fortitude helps with climate and torpor; +4 does not mean 4% less damage taken.",
                " La fortaleza ayuda contra el clima y el letargo; +4 no significa recibir un 4 % menos de daño.",
            ],
            11 => [
                " Ce pourcentage n’est pas le bonus final de qualité d’un objet : le résultat d’un plan reste aléatoire.",
                " This is not the final item-quality bonus: blueprint results still involve randomness.",
                " Este porcentaje no es el bono final de calidad del objeto: los planos mantienen un resultado aleatorio.",
            ],
            7 => [
                " Ne réduit pas le poids des objets.",
                " Does not reduce item weight.",
                " No reduce el peso de los objetos.",
            ],
            _ => ["", "", ""],
        };
        for i in 0..3 {
            texts[i].push_str(extra[i]);
        }
        tip(&mut out, &key, texts);
    }
    for (index, names, base, wild, domestic, default, refkey) in [
        (
            0,
            ["santé", "health", "salud"],
            1100.,
            220.,
            0.27,
            0.2,
            "rexHealth",
        ),
        (
            1,
            ["endurance", "stamina", "resistencia"],
            420.,
            42.,
            0.1,
            1.,
            "rexStamina",
        ),
        (
            3,
            ["oxygène", "oxygen", "oxígeno"],
            150.,
            15.,
            0.1,
            1.,
            "rexOxygen",
        ),
        (
            4,
            ["nourriture", "food", "comida"],
            3000.,
            300.,
            0.1,
            1.,
            "rexFood",
        ),
        (
            7,
            ["poids", "weight", "peso"],
            500.,
            10.,
            0.04,
            1.,
            "rexWeight",
        ),
        (
            8,
            ["dégâts de mêlée", "melee damage", "daño cuerpo a cuerpo"],
            100.,
            5.,
            0.1,
            0.17,
            "rexMelee",
        ),
        (
            9,
            ["vitesse", "movement speed", "velocidad"],
            100.,
            0.,
            0.01,
            1.,
            "rexSpeed",
        ),
    ] {
        let wild_key = format!("PerLevelStatsMultiplier_DinoWild[{index}]");
        let gain = wild * mult(&wild_key, 1.);
        let end = base + 20. * gain;
        let units = if index >= 8 {
            [
                "points de pourcentage",
                "percentage points",
                "puntos porcentuales",
            ]
        } else {
            ["points", "points", "puntos"]
        };
        let texts = if index == 9 {
            [
            "Rex sauvage : +0 de vitesse par point. La vitesse sauvage native n’augmente pas : augmenter ce multiplicateur ne la débloque pas. Les autres espèces et mods peuvent différer.".into(),
            "Wild Rex: +0 speed per point. Native wild speed does not increase: raising this multiplier does not unlock it. Other species and mods may differ.".into(),
            "Rex salvaje: +0 de velocidad por punto. La velocidad salvaje nativa no aumenta: este multiplicador no la desbloquea. Otras especies y mods pueden variar.".into(),
        ]
        } else {
            [
                format!(
                    "Rex sauvage — {} : +{gain:.2} {} par point sauvage (base +{wild:.2} à ×1). Exemple avec 20 points dans cette statistique : {base:.2} → {end:.2}. Un Rex 150 n’a pas 150 points dans chaque statistique ; leur répartition varie.",
                    names[0], units[0]
                ),
                format!(
                    "Wild Rex — {}: +{gain:.2} {} per wild point (base +{wild:.2} at ×1). Example with 20 points in this stat: {base:.2} → {end:.2}. A level 150 Rex does not have 150 points in every stat; allocation varies.",
                    names[1], units[1]
                ),
                format!(
                    "Rex salvaje — {}: +{gain:.2} {} por punto salvaje (base +{wild:.2} a ×1). Ejemplo con 20 puntos en esta estadística: {base:.2} → {end:.2}. Un Rex 150 no tiene 150 puntos en cada estadística; el reparto varía.",
                    names[2], units[2]
                ),
            ]
        };
        tip(&mut out, &wild_key, texts);
        let key = format!("PerLevelStatsMultiplier_DinoTamed[{index}]");
        let solo_mult = if solo {
            match index {
                0 => 2.125,
                8 => 2.353,
                _ => 1.,
            }
        } else {
            1.
        };
        let rate = domestic * mult(&key, default) * solo_mult;
        let start = reference(refkey, base);
        let gain = start * rate;
        let end = start + 5. * gain;
        let symbol = if index >= 8 { " %" } else { "" };
        let mut texts = [
            format!(
                "Rex apprivoisé — {} : +{:.2} % de la valeur de référence par niveau investi. Avec {start:.2}{symbol} avant les niveaux investis : +{gain:.2} {} par point ; après 5 points : {end:.2}{symbol}. Le gain est calculé sur cette référence fixe, sans intérêts composés. Référence illustrative modifiable, pas une lecture du Rex du serveur.",
                names[0],
                rate * 100.,
                units[0]
            ),
            format!(
                "Tamed Rex — {}: +{:.2}% of the reference value per invested level. With {start:.2}{symbol} before invested levels: +{gain:.2} {} per level; after 5 levels: {end:.2}{symbol}. Gains use that fixed reference, without compounding. Editable illustrative baseline, not a reading of your server’s Rex.",
                names[1],
                rate * 100.,
                units[1]
            ),
            format!(
                "Rex domesticado — {}: +{:.2} % del valor de referencia por nivel invertido. Con {start:.2}{symbol} antes de invertir niveles: +{gain:.2} {} por nivel; tras 5 niveles: {end:.2}{symbol}. Se usa esa referencia fija, sin interés compuesto. Referencia ilustrativa editable, no una lectura del Rex del servidor.",
                names[2],
                rate * 100.,
                units[2]
            ),
        ];
        if index == 9 {
            let extra = if speed {
                [
                    " Vitesse autorisée ; les volants nécessitent aussi leur option dédiée et peuvent avoir des restrictions.",
                    " Speed leveling enabled; flyers also require their dedicated option and may have restrictions.",
                    " Velocidad activada; los voladores también requieren su opción y pueden tener restricciones.",
                ]
            } else {
                [
                    " Gain théorique : progression en vitesse désactivée dans ASA.",
                    " Theoretical gain: speed leveling is disabled in ASA.",
                    " Ganancia teórica: aumento de velocidad desactivado en ASA.",
                ]
            };
            for i in 0..3 {
                texts[i].push_str(extra[i]);
            }
        }
        if solo && (index == 0 || index == 8) {
            for (i, extra) in [
                " Bonus solo natif inclus.",
                " Native single-player bonus included.",
                " Bono nativo individual incluido.",
            ]
            .iter()
            .enumerate()
            {
                texts[i].push_str(extra);
            }
        }
        tip(&mut out, &key, texts);
    }
    let solo_add = if solo { 3.571 } else { 1. };
    let hp = 0.5 * mult("PerLevelStatsMultiplier_DinoTamed_Add[0]", 0.14) * solo_add;
    let melee = 50. * mult("PerLevelStatsMultiplier_DinoTamed_Add[8]", 0.14) * solo_add;
    tip(
        &mut out,
        "PerLevelStatsMultiplier_DinoTamed_Add[0]",
        [
            format!(
                "Rex : bonus additif unique de +{hp:.3} PV à l’apprivoisement (0,5 × réglage ; 0,14 donne +0,07 PV hors bonus solo). Ce n’est ni +7 % de santé ni un gain à chaque niveau. Bonus solo inclus si activé."
            ),
            format!(
                "Rex: one-time additive taming bonus of +{hp:.3} HP (0.5 × setting; 0.14 gives +0.07 HP without single-player bonuses). This is neither +7% health nor a gain per level. Single-player bonus included if enabled."
            ),
            format!(
                "Rex: bono aditivo único de +{hp:.3} PV al domesticar (0,5 × ajuste; 0,14 da +0,07 PV sin bonos individuales). No es +7 % de salud ni una ganancia por nivel. Incluye bono individual si está activo."
            ),
        ],
    );
    tip(
        &mut out,
        "PerLevelStatsMultiplier_DinoTamed_Add[8]",
        [
            format!(
                "Rex : +{melee:.2} points de pourcentage de mêlée, une seule fois à l’apprivoisement, avant le bonus d’efficacité. Exemple isolé : 100 % → {:.2} %. Ce n’est pas un gain par niveau. Bonus solo inclus si activé.",
                100. + melee
            ),
            format!(
                "Rex: +{melee:.2} melee percentage points once at taming, before the effectiveness bonus. Isolated example: 100% → {:.2}%. Not a per-level gain. Single-player bonus included if enabled.",
                100. + melee
            ),
            format!(
                "Rex: +{melee:.2} puntos porcentuales de daño una vez al domesticar, antes del bono de eficacia. Ejemplo aislado: 100 % → {:.2} %. No es una ganancia por nivel. Incluye bono individual si está activo.",
                100. + melee
            ),
        ],
    );
    tip(&mut out,"PerLevelStatsMultiplier_DinoTamed_Affinity[0]",[
        "Rex : bonus d’efficacité sur la santé = 0, quel que soit ce curseur, car son coefficient natif est nul. Ce réglage peut affecter d’autres espèces ; il n’ajoute pas de PV à chaque niveau.".into(),
        "Rex: effectiveness health bonus = 0 regardless of this slider, because its native coefficient is zero. This can affect other species; it does not add HP per level.".into(),
        "Rex: bono de eficacia sobre salud = 0 con cualquier valor, porque su coeficiente nativo es cero. Puede afectar a otras especies; no añade PV por nivel.".into(),
    ]);
    let affinity = 0.4
        * mult("PerLevelStatsMultiplier_DinoTamed_Affinity[8]", 0.44)
        * if solo { 2.273 } else { 1. };
    tip(
        &mut out,
        "PerLevelStatsMultiplier_DinoTamed_Affinity[8]",
        [
            format!(
                "Rex : bonus multiplicatif de mêlée +{:.2} % à 100 % d’efficacité, ou +{:.2} % à 50 %. Exemple après bonus additif : {:.2} % → {:.2} % à 100 % d’efficacité. Application unique à l’apprivoisement, pas par niveau. Bonus solo inclus si activé.",
                affinity * 100.,
                affinity * 50.,
                100. + melee,
                (100. + melee) * (1. + affinity)
            ),
            format!(
                "Rex: multiplicative melee bonus +{:.2}% at 100% effectiveness, or +{:.2}% at 50%. Example after additive bonus: {:.2}% → {:.2}% at 100% effectiveness. Applied once at taming, not per level. Single-player bonus included if enabled.",
                affinity * 100.,
                affinity * 50.,
                100. + melee,
                (100. + melee) * (1. + affinity)
            ),
            format!(
                "Rex: bono multiplicativo de daño +{:.2} % al 100 % de eficacia, o +{:.2} % al 50 %. Ejemplo tras bono aditivo: {:.2} % → {:.2} % al 100 % de eficacia. Se aplica una vez al domesticar, no por nivel. Incluye bono individual si está activo.",
                affinity * 100.,
                affinity * 50.,
                100. + melee,
                (100. + melee) * (1. + affinity)
            ),
        ],
    );
    // Zero is a special INI value, not a reliable way to disable native stat gains.
    for (key, value) in &mut out {
        if get(key, -1.) == 0. {
            for (lang, text) in [
                (
                    "fr",
                    " Attention : 0 peut être interprété comme 1 par ARK ; estimation avec repli à 1. Utilisez une petite valeur positive pour presque annuler le gain.",
                ),
                (
                    "en",
                    " Warning: ARK may interpret 0 as 1; this estimate uses that fallback. Use a small positive value to nearly disable gains.",
                ),
                (
                    "es",
                    " Atención: ARK puede interpretar 0 como 1; esta estimación usa ese valor. Usa un valor positivo pequeño para casi anular la ganancia.",
                ),
            ] {
                let s = value[lang].as_str().unwrap().to_owned() + text;
                value[lang] = json!(s);
            }
        }
    }
    for key in ["PlayerResistanceMultiplier", "DinoResistanceMultiplier"] {
        let damage = 100. * get(key, 1.);
        tip(
            &mut out,
            key,
            [
                format!(
                    "Coup de référence de 100 dégâts sans armure : environ {damage:.2} dégâts reçus. Plus bas = moins de dégâts. Ce réglage est distinct de la fortitude ; armure, buffs et attaques spéciales peuvent modifier le résultat."
                ),
                format!(
                    "Reference hit of 100 damage without armor: about {damage:.2} damage taken. Lower means less damage. Separate from fortitude; armor, buffs and special attacks can change the result."
                ),
                format!(
                    "Golpe de referencia de 100 de daño sin armadura: unos {damage:.2} de daño recibido. Menor valor = menos daño. Es distinto de la fortaleza; armadura, bonos y ataques especiales pueden variar el resultado."
                ),
            ],
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_exposed_stat_has_three_localized_examples() {
        let tips = calculate(&Map::new(), &Value::Null);
        for field in crate::config::schema()
            .iter()
            .filter(|f| f.key.starts_with("PerLevelStatsMultiplier_"))
        {
            for lang in ["fr", "en", "es"] {
                assert!(
                    !tips[field.key][lang].as_str().unwrap_or("").is_empty(),
                    "{} {lang}",
                    field.key
                );
            }
        }
    }
    #[test]
    fn speed_fortitude_and_rex_domestic_health_use_distinct_units_and_rates() {
        let values=serde_json::from_value(json!({"PerLevelStatsMultiplier_Player[9]":2,"PerLevelStatsMultiplier_Player[10]":2,"PerLevelStatsMultiplier_Player[0]":2})).unwrap();
        let tips = calculate(&values, &json!({"rexHealth":11000}));
        assert!(
            tips["PerLevelStatsMultiplier_Player[9]"]["en"]
                .as_str()
                .unwrap()
                .contains("+3.00 percentage points")
        );
        assert!(
            tips["PerLevelStatsMultiplier_Player[9]"]["en"]
                .as_str()
                .unwrap()
                .contains("enable speed leveling")
        );
        assert!(
            tips["PerLevelStatsMultiplier_Player[10]"]["en"]
                .as_str()
                .unwrap()
                .contains("+4.00 points")
        );
        assert!(
            tips["PerLevelStatsMultiplier_Player[0]"]["en"]
                .as_str()
                .unwrap()
                .contains("+20.00 points")
        );
        assert!(
            tips["PerLevelStatsMultiplier_DinoTamed[0]"]["en"]
                .as_str()
                .unwrap()
                .contains("+594.00 points")
        );
        assert!(
            tips["PerLevelStatsMultiplier_DinoTamed[0]"]["en"]
                .as_str()
                .unwrap()
                .contains("13970.00")
        );
        assert!(
            tips["PerLevelStatsMultiplier_DinoTamed[8]"]["en"]
                .as_str()
                .unwrap()
                .contains("+1.70%")
        );
    }
    #[test]
    fn taming_bonuses_zero_coefficients_and_native_solo_are_not_generic_multipliers() {
        let tips = calculate(&Map::new(), &Value::Null);
        assert!(
            tips["PerLevelStatsMultiplier_DinoWild[9]"]["en"]
                .as_str()
                .unwrap()
                .contains("+0 speed")
        );
        assert!(
            tips["PerLevelStatsMultiplier_DinoTamed_Add[0]"]["en"]
                .as_str()
                .unwrap()
                .contains("+0.070 HP")
        );
        assert!(
            tips["PerLevelStatsMultiplier_DinoTamed_Affinity[0]"]["en"]
                .as_str()
                .unwrap()
                .contains("bonus = 0")
        );
        assert!(
            tips["PerLevelStatsMultiplier_DinoTamed_Affinity[8]"]["en"]
                .as_str()
                .unwrap()
                .contains("125.83%")
        );
        let solo = calculate(
            &serde_json::from_value(
                json!({"bUseSingleplayerSettings":true,"PerLevelStatsMultiplier_Player[0]":0}),
            )
            .unwrap(),
            &Value::Null,
        );
        assert!(
            solo["PerLevelStatsMultiplier_DinoTamed[0]"]["en"]
                .as_str()
                .unwrap()
                .contains("+11.48%")
        );
        assert!(
            solo["PerLevelStatsMultiplier_Player[0]"]["en"]
                .as_str()
                .unwrap()
                .contains("interpret 0 as 1")
        );
    }
}
