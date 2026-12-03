# Modifications

## 2.6.2 — 3 décembre 2026

- Exemples dynamiques pour toutes les statistiques par point : joueur, dinos sauvages, dinos apprivoisés, bonus additifs et bonus d’efficacité. Unités adaptées : valeurs absolues, points de pourcentage et pourcentage de la référence avant niveaux investis.
- Références Rex modifiables par statistique ; distinction vitesse sauvage sans effet, progression en vitesse ASA et fortitude (sans réduction directe des dégâts). Prise en compte des valeurs natives différentes pour santé/mêlée apprivoisées et des bonus solo ; avertissement du repli possible de la valeur zéro.
- Exemples de dégâts reçus séparés de la fortitude, traductions anglais/français/espagnol.


## 2.6.1 — 3 décembre 2026

- Retour de l’enregistrement automatique des curseurs et cases, avec délai court et protection des modifications concurrentes. Fermeture de la fenêtre du serveur après enregistrement ; proposition Junie et restauration toujours vérifiées avant confirmation.
- Sauvegardes des réglages guidés par serveur toutes les 24 heures pendant que le panneau fonctionne, conservées dix jours (dix instantanés au maximum). Premier instantané de référence avant modification ; reprise après interruption sans inventer de sauvegardes manquantes. Valeurs en attente incluses, ports et secrets exclus.
- Bibliothèque de profils conservée ; chargement appliqué automatiquement. Restauration des sauvegardes quotidiennes avec aperçu et confirmation, conservation des mots de passe et ports actuels.


## 2.6.0 — 3 décembre 2026

- Suppression des cartes Solo/Duo et de l’autosauvegarde des curseurs : les modifications restent en brouillon, puis un aperçu et une confirmation sont requis. Les anciennes requêtes d’autosauvegarde sont refusées.
- Profils de réglages nommés : création, chargement en brouillon, remplacement et suppression. Chargement sans application implicite ; secrets et identité des serveurs exclus.
- Historique persistant des dix dernières validations de chaque serveur, avec restauration préparée puis confirmée. Inclut copies/imports et modifications de réglages guidés effectuées en INI ; secrets, ports et clés inconnues ne sont pas restaurés. Un journal préalable protège la récupération après interruption.
- Administration ARK déplacée dans Paramètres, à droite des mods sous les ports ; mot de passe masqué, conservation si le champ reste vide, enregistrement explicite.
- RCON préparé automatiquement avant chaque lancement : activation, port du profil et conservation du mot de passe existant, ou génération d’un secret local s’il manque. Un serveur déjà lancé sans RCON nécessite un redémarrage ; aucun arrêt forcé implicite.
- Bouton « Tout mettre à jour » à gauche d’« Ajouter un serveur » lorsque des builds diffèrent. Aperçu, confirmation, sauvegarde/arrêt propre des serveurs actifs puis relancement après vérification ; serveurs arrêtés maintenus arrêtés. Serveurs occupés ou actifs sans RCON ignorés, erreurs isolées sans forcer l’arrêt.

## 2.5.2 — 1 décembre 2026

- Bouton « Copier vers un autre serveur » à droite d’Édition texte INI, avec sélection du destinataire, aperçu des différences et confirmation.
- Copie des réglages guidés, valeurs par défaut et changements source en attente inclus. Identité, ports, carte, mods, secrets et clés INI inconnues du destinataire préservés.
- Application immédiate avec sauvegarde des INI si le destinataire est arrêté ; mise en attente persistante jusqu’à son arrêt s’il est actif ou occupé, sans interruption automatique.
- Copie refusée si les réglages ont changé depuis l’aperçu. Interface anglais, français et espagnol ; tests avec deux profils et un processus fictifs.

## 2.5.1 — 1 décembre 2026

- Exemples sous les curseurs pour une pioche métal légendaire à 200 %, les dégâts de récolte des dinos et la qualité du butin ; références fictives explicitement signalées et calibrables sans toucher aux INI.
- Exemples d’imprégnation du Rex : bonus des statistiques, délai de grâce et perte après retard, en complément du calendrier et de l’alerte 100 % existants.
- Scénarios recalculés pour la ponte, les cultures, le cycle jour/nuit combiné, la faim, la soif, l’endurance, la régénération, le poids, les volants et les piles d’objets.
- Exemples anglais/français/espagnol, actualisés au changement de langue ; rappel de l’enregistrement automatique des curseurs et du bouton Enregistrer en édition texte.

## 2.5.0 — 1 décembre 2026

- Accès distant HTTPS privé via Tailscale Serve et certificat reconnu ; les mots de passe et sessions sont refusés sur HTTP distant. Cookies HTTPS `Secure`, `HttpOnly`, `SameSite=Strict`, séparés des sessions locales. Aucun Funnel ni ouverture publique.
- Cartes simplifiées : commande `open IP:port` sous le port de jeu, copie en un clic et état de disponibilité automatique.
- Fenêtre élargie à trois onglets : Paramètres (profil), Configuration INI, LOG & more (statistiques, journaux/RCON, maintenance, sauvegardes et planification).
- Vérification du build public au démarrage puis toutes les dix minutes, partagée entre les cartes. Chaque lancement vérifie le build (cache de fraîcheur maximale 60 secondes), sans télécharger ARK.
- Si une mise à jour est disponible, choix entre version installée et mise à jour suivie du lancement. Un échec ou un manifeste incomplet laisse le serveur arrêté.
- Traductions anglais, français et espagnol adaptées ; tests sur installations fictives et validation d’un certificat Tailscale réel.

## 1.7.0 — 25 novembre 2026

- Lancement, vérification ASA, installation et confirmation de mise à jour restent dans la carte ; les statistiques s’ouvrent uniquement sur demande.
- Masquage ciblé en Rust des fenêtres créées par le processus ARK, y compris après récupération d’un serveur déjà lancé ; aucun déplacement vers un autre bureau Windows.
- Instances SteamCMD isolées par profil, avec caches et dossiers de travail distincts, permettant plusieurs tâches simultanées sur des serveurs différents.
- Maintien de l’exclusion des opérations concurrentes sur un même serveur et du blocage de la mise à jour du panneau pendant les tâches.
- CPU, RAM et débits d’E/S propres à chaque processus ARK dans sa carte ; CPU normalisé à la puissance totale de la machine. Réseau global conservé en haut, sans lui attribuer un faux débit par serveur.


## 1.6.0 — 25 novembre 2026

- Cartes compactes sur trois colonnes sur grand écran, deux sur écran intermédiaire et une sur mobile ; palette conservée.
- Liste des serveurs lancés dans la barre latérale, accès aux statistiques et bouton Rejoindre.
- Pastilles vert/orange/bleu/rouge avec test RCON local périodique ; délai de démarrage de quinze minutes avant de signaler une absence de réponse.
- Statistiques par serveur : processus, mémoire, durée de fonctionnement et réponse ListPlayers.
- Export des réglages en JSON et import sur un autre serveur, sans transférer ports, adresses ni secrets ; import INI/texte UTF-8 ou UTF-16 en brouillon dans l’éditeur.
- Planification persistante par serveur : sauvegarde toutes les N heures (2 par défaut), redémarrage quotidien et vérification/mise à jour ASA quotidienne avec préavis en jeu personnalisable.
- Arrêt propre confirmé avant copie du monde, sauvegarde vérifiée avant mise à jour, relance uniquement si le serveur était actif ; aucune relance après une mise à jour échouée.

## 1.5.0 — 25 novembre 2026

- Lancement ARK sans fenêtre de journal : suppression de `-log`, sortie standard récupérée dans le panneau et mode sans console.
- Historique glissant de dix minutes du CPU, de la RAM et des débits disque/réseau de l’hôte : graphiques consultables à la souris ou au clavier, échantillonnage toutes les deux secondes et sauvegarde locale toutes les dix secondes.
- Vérification et téléchargement des mises à jour depuis les publications publiques et références Git, sans utiliser l’API REST GitHub ni demander de compte.
- Conservation des contrôles du tag, du commit, de la taille et de SHA-256 avant activation.
- Nouveau raccourci « Mettre a jour ARK Panel.vbs » pour préparer une mise à jour, y compris depuis une ancienne version bloquée par le quota API.

## 1.4.0 — 25 novembre 2026

- Barre SteamCMD avec pourcentage réel directement dans les cartes de serveur, sans ouvrir le terminal.
- Favoris dans le panneau, tri prioritaire et filtre des favoris dans la liste des serveurs.
- Choix et mémorisation de l’adresse de connexion par serveur, détection des IP locales et Tailscale, utilisation du port de jeu.
- Bouton Rejoindre via Steam avec demande de connexion ASA et commande open IP:port à copier en secours ; la connexion automatique dépend du client ASA et reste à valider en jeu.


## 1.3.2 — 25 novembre 2026

- Diagnostics détaillés ouverts par défaut, toujours repliables, avec couleurs distinctes pour erreurs, avertissements, succès et activité.
- Palette inspirée d’ARK : turquoise, bleu, améthyste et ambre, dégradés du logo, titres et progression, accents colorés des performances.


## 1.3.1 — 25 novembre 2026

- Ligne CPU, RAM, débits disque et réseau sous les barres de progression ASA et SteamCMD, actualisée toutes les deux secondes avec les mesures de la machine hôte.


## 1.3.0 — 25 novembre 2026

- Tâches SteamCMD sans fenêtre CMD, progression dans l’interface web et résultat explicite pour la vérification du build ASA.
- Barre animée pendant les étapes sans mesure, pourcentage réel des fichiers lorsque SteamCMD le fournit, diagnostics détaillés repliables.
- Icône de notification Windows native en Rust : ouverture du panneau, menu de fermeture et réapparition après redémarrage d’Explorer.
- Bouton d’activation/désactivation du démarrage à l’ouverture de session Windows, avec conservation des données et du port.


## 1.2.1 — 25 novembre 2026

- Rafraîchissement des informations ASA avant installation ; nouvelle tentative unique pour l’erreur SteamCMD « Missing configuration », avec diagnostic explicite si elle persiste.
- Prise en charge du redémarrage de SteamCMD après sa propre mise à jour pendant une vérification ou installation.
- Console Windows conservée jusqu’à Entrée, accents UTF-8 et résultat final conservé dans le terminal web.

## 1.2.0 — 25 novembre 2026

- Sélection native de dossiers Windows pour SteamCMD et les serveurs, y compris sur un autre disque.
- Installation et initialisation de SteamCMD avec console Windows facultative et terminal de diagnostic web.
- Vérification du build public ASA distincte de la confirmation de mise à jour ; connexion Steam anonyme.
- Mesures CPU, RAM, espace disque, débits disque et réseau de la machine hôte.
- Lancement du serveur avec accès direct aux journaux ; suivi des tâches SteamCMD après redémarrage du panneau.

## 1.1.0 — 23 novembre 2026

- Sélection des dix cartes ASA disponibles par nom lisible, conservation du code de lancement et option de carte personnalisée.
- Vérification de SteamCMD avant la confirmation d’installation d’ARK ; proposition de téléchargement depuis Valve si l’outil manque.
- Installation du bootstrap SteamCMD dans les données du panneau, vérification ZIP/PE et enregistrement du chemin sans lancement automatique d’ARK.
- Éditeur guidé de 33 réglages répartis en sept catégories, avec curseurs, valeurs précises, interrupteurs et recherche.
- Préréglages Solo PvE confort et Duo PvE équilibré : aperçu en brouillon avant enregistrement.
- Conservation des options inconnues, des commentaires et des clés répétées ; détection de changements externes et retour aux fichiers précédents si une écriture échoue.
- Lecture des fichiers INI avec marqueur UTF-8 BOM, y compris pour le mot de passe RCON.
- Rechargement de l’interface lors des prochains changements de version, avec conservation des brouillons non enregistrés.

Depuis une page ouverte en 1.0.x, actualiser le navigateur après la mise à jour du panneau pour charger la nouvelle interface.

## 1.0.1

- Correction de la récupération des processus Windows lorsque leurs chemins utilisent des séparateurs différents.

## 1.0.0

- Première version du panneau web Rust pour Windows : profils, SteamCMD, RCON, configurations, sauvegardes et mises à jour GitHub.
