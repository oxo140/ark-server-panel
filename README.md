# ARK Server Panel

### Version 2.6.2 — Exemples par statistique

Chaque réglage par point affiche son propre exemple dynamique : joueur, Rex sauvage, Rex apprivoisé et bonus uniques d’apprivoisement. Les unités distinguent les points absolus, les points de pourcentage et les gains calculés sur la valeur fixe avant les niveaux investis. Les références du Rex sont modifiables uniquement pour le calcul ; elles ne sont pas lues sur les dinos du serveur et ne modifient pas les INI.

La fortitude est distinguée de la réduction des dégâts ; la vitesse nécessite les options ASA correspondantes. Les points sauvages de vitesse du Rex et son bonus d’efficacité en santé n’ont pas d’effet natif. Les coefficients santé/mêlée apprivoisées utilisent directement les valeurs INI, et les bonus solo natifs sont inclus lorsqu’ils sont activés. Les mods, traits et effets temporaires peuvent changer les résultats.

Sources des coefficients : [données extraites ARK Smart Breeding](https://github.com/cadon/ARKStatsExtractor/blob/dev/ARKBreedingStats/json/values/values.json), [formule des statistiques](https://ark.wiki.gg/wiki/Creature_stats_calculation), [vitesse](https://ark.wiki.gg/wiki/Movement_Speed), [fortitude](https://ark.wiki.gg/wiki/Fortitude).


### Version 2.6.1 — Enregistrement automatique et sauvegardes quotidiennes

Les curseurs et cases des réglages guidés sont enregistrés automatiquement après une courte pause. Attendez **Tous les réglages sont enregistrés** avant de fermer le navigateur. Le bouton **Enregistrer maintenant** permet de terminer sans attendre. Un serveur actif conserve les modifications en attente, appliquées aux fichiers après son arrêt. Les propositions Junie et restaurations gardent un aperçu et une confirmation ; l’éditeur texte INI et le mot de passe administrateur conservent leurs boutons explicites.

**Sauvegardes des réglages** remplace l’historique des dix validations : un instantané effectif par serveur toutes les 24 heures, conservé pendant dix jours, au maximum dix instantanés. La première référence est créée au chargement ou avant la première modification. Le panneau doit fonctionner pour effectuer les sauvegardes, sans dépendre d’un navigateur ouvert. Au redémarrage après interruption, une sauvegarde est faite si nécessaire ; les jours manquants ne sont pas reconstitués. Les réglages en attente sont inclus. Restaurer prépare les valeurs de cet instantané puis demande confirmation, en préservant les ports, mots de passe et clés INI inconnues actuels. Les profils nommés restent disponibles et leur chargement enregistre automatiquement leurs valeurs.


### Version 2.6.0 — Profils, validation et retours arrière

Les cartes Solo/Duo sont remplacées par une bibliothèque de **profils de réglages nommés**. Créer ou mettre à jour un profil enregistre un modèle réutilisable, sans modifier le serveur. Charger un profil prépare les curseurs en brouillon. **Vérifier et confirmer les changements** affiche les différences ; seul **Confirmer et enregistrer** applique les modifications. Fermer sans confirmer abandonne les brouillons après avertissement. L’autosauvegarde des curseurs est désactivée, y compris les requêtes provenant d’anciens onglets.

L’**historique des réglages** conserve les dix dernières validations par serveur. **Préparer la restauration** charge les valeurs précédentes pour nouvel aperçu et confirmation. Les copies entre serveurs, imports JSON et changements des réglages guidés depuis l’éditeur INI sont inclus. Le retour arrière porte sur les réglages du jeu, sans restaurer les ports, mots de passe, identité du serveur ou clés INI inconnues. Chaque validation est protégée par un journal avant écriture ; après une interruption, un point dont l’état n’est pas certain est signalé. Les profils nommés et l’historique persistent au redémarrage. Pour un serveur actif, les changements confirmés sont conservés en attente puis appliqués après son arrêt.

L’administration ARK est désormais à droite des mods dans **Paramètres**, sous les ports. Le mot de passe reste masqué, n’est jamais relu par l’interface et est conservé si le champ est laissé vide. RCON est automatiquement préparé avant chaque lancement : `RCONEnabled=True`, port du profil, secret existant conservé ou nouveau mot de passe aléatoire local si absent. Cette préparation ne peut pas activer RCON rétroactivement dans un processus déjà lancé sans RCON : ce serveur doit être redémarré une fois. Le panneau ne remplace jamais un échec d’arrêt propre par un arrêt forcé automatique.

**Tout mettre à jour**, à gauche d’**Ajouter un serveur**, apparaît quand des builds diffèrent. Vérifiez la liste puis confirmez : les serveurs déjà à jour sont ignorés ; les actifs sont sauvegardés et arrêtés par RCON, mis à jour puis relancés si la vérification réussit ; les arrêtés restent arrêtés. Les serveurs occupés ou actifs sans RCON sont signalés et ignorés. Les téléchargements sont traités successivement et les erreurs sont isolées par serveur.

Vérifications isolées : `node tests/settings-workflow.cjs`, `node tests/bulk-updates.cjs`, `node tests/lifecycle-clusters.cjs`. Elles utilisent des profils, fichiers, processus ARK et SteamCMD fictifs ; aucun téléchargement ARK n’est nécessaire.

### Version 2.5.2 — Copie entre serveurs

Dans **Configuration INI**, le bouton **Copier vers un autre serveur**, à droite d’**Édition texte INI**, permet de choisir le destinataire et de vérifier les différences avant confirmation. Il copie les réglages guidés enregistrés, y compris les valeurs par défaut et les changements source en attente. L’identité du destinataire (nom, carte, dossiers, ports, mods), ses mots de passe et les réglages INI inconnus sont conservés. Une modification concurrente invalide l’aperçu.

Le destinataire arrêté reçoit les réglages immédiatement, avec sauvegarde des INI précédents. Pour un serveur actif ou occupé, la copie est enregistrée dans le panneau puis appliquée automatiquement après son arrêt ; aucun serveur n’est interrompu par la copie. Pour transférer vers une autre installation du panneau, l’export/import JSON existant reste disponible. Test isolé : `node tests/tuning-copy.cjs`.

### Version 2.5.1 — Exemples des réglages

Les exemples se recalculent sous les curseurs, en anglais, français ou espagnol : récolte avec pioche métal à 200 %, imprégnation Rex, agriculture, jour/nuit, survie et piles d’objets. Les scénarios de temps et de récolte indiquent leur référence illustrative : ce ne sont pas des mesures universelles du jeu. Pour la pioche, remplacez les 10 coups / 100 ressources fictifs par vos mesures avec cette pioche à 200 % sur le même rocher. Les références de calcul ne changent aucun INI.

Les curseurs sont enregistrés après 650 ms sans modification. Attendez **Tous les réglages sont enregistrés** avant de fermer l’onglet du navigateur. Le bouton de fermeture de la fenêtre de configuration termine l’enregistrement en attente ; une fermeture immédiate du navigateur ou une coupure réseau ne peut pas garantir la livraison. Avec un serveur actif, les réglages sont conservés dans le panneau et appliqués après son arrêt. Les brouillons Junie et l’édition texte INI gardent leur validation explicite.

### Version 2.5.0 — HTTPS privé et gestion des serveurs simplifiée

Les cartes affichent directement `open IP:port`, avec copie de la commande. **Paramètres** ouvre une fenêtre élargie à trois onglets : profil du serveur, **Configuration INI**, et **LOG & more** (statistiques, journaux/RCON, maintenance, sauvegardes, planification). Les champs du profil sont verrouillés pendant l’exécution ; les réglages INI conservent leur enregistrement automatique.

Le build public ASA est vérifié automatiquement, sans téléchargement du jeu, puis partagé entre les profils. Un lancement utilise une vérification datant de moins d’une minute ou relance SteamCMD en arrière-plan. Si une version différente est disponible, choisissez **Lancer la version installée** ou **Mettre à jour puis lancer**. L’installation ne démarre qu’après ce choix. En cas d’échec ou de manifeste incomplet, le serveur reste arrêté. La validation manuelle des fichiers reste accessible dans **LOG & more**.

**Accès distant sécurisé :** sur le PC hôte, ouvrez le panneau local `http://127.0.0.1:3080`, créez votre compte administrateur puis activez **HTTPS privé** dans les paramètres du panneau. Tailscale Serve fournit un lien `https://nom-machine.tailnet.ts.net` (éventuellement avec un port). Tailscale doit être connecté, MagicDNS et les certificats HTTPS autorisés dans l’administration du tailnet. Utilisez ce lien depuis les autres appareils autorisés. Aucun Funnel ni accès Internet public n’est activé. Les autres services Serve sont conservés ; un port libre parmi 443, 8443 et 10000 est choisi.

La connexion par mot de passe et les sessions sont **bloquées sur HTTP distant**, même avec des en-têtes de proxy falsifiés. Le cookie HTTPS utilise `Secure; HttpOnly; SameSite=Strict` et les anciennes sessions HTTP ne sont pas acceptées en HTTPS. La clé du raccourci reste réservée à l’accès local et n’est jamais incluse dans un lien distant. L’activation distante existante migre vers HTTPS au prochain démarrage ; si Tailscale n’est pas prêt, l’accès local reste disponible et l’accès distant échoue sans repli HTTP.

Tests : `cargo test`, `cargo clippy -- -D warnings`, `node tests/server-workspace.cjs`, `node tests/remote-access.cjs`, `node tests/account-access.cjs`, et les tests INI/langues. Les tests de lancement emploient de faux exécutables SteamCMD et ARK ; le test Serve utilise un faux daemon isolé. Aucun téléchargement ARK n’est nécessaire.

### Stockage et corbeille

**Stockage & corbeille** présente les tailles mesurées des serveurs, de leurs sauvegardes et de leurs outils propres au panneau, ainsi que l’espace libre des volumes. Le calcul se lance en arrière-plan, à la demande. Les cartes des serveurs affichent ensuite cette taille. **Mettre à la corbeille** retire le profil de la liste sans déplacer ni supprimer son dossier. Ce dossier reste réservé jusqu’à restauration ou vidage. **Restaurer le serveur** rétablit le profil si ses ports et son dossier sont disponibles.

**Vider la corbeille définitivement** demande confirmation avec les noms et dossiers concernés. Il supprime uniquement ces dossiers de jeu et leurs données associées au panneau (sauvegardes, instance SteamCMD, journaux et fichiers par profil). Les données partagées du cluster sont conservées. Les serveurs en cours d’exécution, les dossiers recouvrant un profil actif, les dossiers remplacés depuis la mise à la corbeille et les liens/jonctions sont refusés. Une suppression interrompue reste signalée et peut être relancée ; elle n’est pas présentée comme une restauration sûre. Aucun arrêt forcé n’est envoyé pour vider la corbeille.

Le bilan indique la taille des fichiers supprimés et l’espace libre réel avant/après sur chaque volume. La taille logique des fichiers et la variation d’espace libre peuvent différer (compression, fichiers partagés, autres activités du disque). Les tests de suppression portent exclusivement sur des dossiers fictifs temporaires : `node tests/trash-integration.cjs`.

**Paramètres ARK** remplace « Un ARK à votre rythme ». Les modifications des curseurs, valeurs et cases des réglages guidés sont enregistrées automatiquement après une courte pause. Le panneau affiche l’état de l’enregistrement ; **Enregistrer maintenant** permet de le déclencher immédiatement. Les valeurs invalides ne sont pas envoyées et les modifications réalisées pendant une sauvegarde sont traitées ensuite.

Lorsque le serveur ou une opération utilise ses fichiers, les valeurs guidées sont conservées dans `tuning-pending-<profil>.json`, hors des INI. Elles survivent à la fermeture de la page et au redémarrage du panneau. Rust les applique automatiquement lorsque le serveur est arrêté et libre, ou avant son prochain lancement. Si les INI ou le profil ont changé entre-temps, le panneau refuse de les écraser et propose d’annuler les réglages en attente. Les copies de sécurité habituelles précèdent les écritures. L’éditeur texte INI conserve son enregistrement manuel ; les propositions Junie restent des brouillons tant que vous ne les enregistrez pas ou ne modifiez pas leurs curseurs.

L’onglet **Administration / RCON**, sous le titre Paramètres ARK, permet d’activer RCON et de définir `ServerAdminPassword`. Le port reprend celui du profil. Le serveur doit être arrêté pour cette configuration ; elle prend effet au prochain lancement. Le mot de passe saisi est enregistré à la sortie du champ, puis effacé du formulaire. Un champ vide conserve le mot de passe actuel, qui n’est jamais affiché. Pour éviter les ambiguïtés INI/console, les nouveaux mots de passe ARK doivent contenir 8 à 128 caractères ASCII sans espace, guillemet, point-virgule, `#` ni antislash. Ce mot de passe du jeu reste distinct du compte de connexion au panneau, et exclu des réglages guidés, de leurs exports, de la file d’attente et du contexte Junie.

Vérification isolée : `node tests/ark-autosave.cjs` couvre les changements pendant une requête, la file durable avec un faux serveur actif et son application après arrêt, puis le formulaire RCON sans fuite de mot de passe.

### Version 2.3.1 — Liste et gestion des clusters enregistrés

L’onglet **Clusters** présente les clusters sauvegardés avec leurs membres, leur état et les autorisations de transfert. **Gérer ce cluster** ouvre un éditeur distinct ; **Enregistrer ce cluster** ferme l’éditeur et actualise la liste. **Annuler** abandonne le brouillon. Une erreur de sauvegarde conserve les modifications pour correction. **Retirer ce cluster** demande confirmation puis enregistre le retrait ; les fichiers de transfert sont conservés.

La liste est rechargée à l’ouverture de l’onglet et les états des membres suivent les actualisations du panneau. Les serveurs actifs d’un cluster inchangé ne bloquent plus l’enregistrement d’un autre cluster et leurs INI ne sont pas réécrits. Les contrôles de révision et les copies de sécurité restent appliqués.

### Version 2.3.0 — Connexion par identifiant et mot de passe

Depuis le raccourci local sur le PC hôte, ouvrez **Settings → Administrator account** (ou **Paramètres → Compte administrateur**) et créez votre identifiant et mot de passe. Un seul compte administrateur gère le panneau, comme pour M-Team. Aucun compte ni mot de passe par défaut n’est créé. L’identifiant accepte 3 à 64 caractères simples ; le mot de passe doit avoir entre 12 et 256 caractères. Pour les changer, renseignez le mot de passe actuel.

Les autres PC ouvrent l’adresse Tailscale et saisissent ce compte. Les liens copiés ne contiennent plus de clé. La clé du raccourci reste utilisable uniquement depuis une connexion TCP locale au PC hôte, jamais à distance. Les requêtes du navigateur restent contrôlées par leur hôte et leur origine.

Rust conserve un hachage Argon2id salé dans `admin-account.json`, sans mot de passe en clair. La session utilise un cookie opaque `HttpOnly`, `SameSite=Strict`, valable 12 heures. Seul son hachage est conservé dans `auth-sessions.json` ; elle reste valable après mise à jour/redémarrage du panneau. **Déconnexion** révoque la session ; changer le compte révoque toutes les sessions. Les tentatives de connexion sont limitées par IP et globalement, et les calculs Argon2 sont exécutés hors du serveur HTTP avec une concurrence limitée.

L’accès distant utilise désormais HTTPS privé via Tailscale Serve ; voir la procédure en tête du document. Les fichiers d’authentification restent dans les données locales, hors du dépôt, des exports et du contexte Junie.

Test : `node tests/account-access.cjs` vérifie les comptes fictifs, les sessions locales, les formulaires et la rotation du mot de passe. `node tests/remote-access.cjs` vérifie l’entrée HTTPS avec un faux Tailscale, sans modifier le tailnet.

### Version 2.2.0 — Arrêt, clusters et accès distant

- **Arrêter proprement** lance une tâche Rust et répond immédiatement à la page. Le panneau envoie `SaveWorld`, puis `DoExit` après authentification RCON ; il confirme l’arrêt en surveillant le processus pendant cinq minutes. Une fermeture de la connexion par `DoExit` n’est plus considérée comme un échec. RCON doit être activé avec un mot de passe administrateur. Si la sauvegarde RCON échoue, le panneau affiche le diagnostic et ne force pas l’arrêt.
- **Stop forcé** est distinct, avec confirmation de la perte possible de progression non sauvegardée. Windows termine uniquement le processus dont le chemin et l’heure de création correspondent au serveur. Il reste disponible pendant un arrêt propre bloqué, mais pas pendant une sauvegarde, une restauration ou SteamCMD.
- **Clusters** regroupe les profils de cette machine. Sélectionnez les membres et cochez les transferts d’objets, dinos et personnages (envoi et réception ensemble). Tous les membres concernés doivent être arrêtés lors de l’enregistrement. Le panneau applique les clés `PreventUpload*`, `PreventDownload*` et `noTributeDownloads` dans `GameUserSettings.ini`, avec copies de sécurité et retour arrière si une écriture échoue. Au lancement, les membres partagent `-clusterid`, `-ClusterDirOverride` et le filtrage `-NoTransferFromFiltering`. La politique du cluster est réappliquée au lancement. Les autres réglages restent conservés. Un membre retiré conserve les fichiers de transfert mais ses transferts sont bloqués. Les clusters entre plusieurs hôtes et la migration d’anciens fichiers de transfert ne sont pas gérés. Les transferts réels doivent être vérifiés en jeu ; les restrictions de cartes/mods continuent à s’appliquer. [Paramètres ARK documentés](https://ark.wiki.gg/wiki/Server_configuration).
- Dans les paramètres du panneau local, activez HTTPS privé via Tailscale et copiez le lien `.ts.net`, sans clé. Le compte administrateur est requis à distance. Le pare-feu et les règles du tailnet peuvent limiter l’accès.
- Junie reçoit une consigne explicite pour répondre dans la langue active de la page (anglais, français ou espagnol), y compris pour les raisons associées aux réglages. Les clés techniques restent inchangées. Une réponse déjà produite conserve sa langue d’origine.

Vérifications isolées : `node tests/lifecycle-clusters.cjs` simule ARK et RCON ; `node tests/remote-access.cjs` simule Serve et contrôle la route HTTPS, sans démarrer ARK.

### Version 2.1.0 — Assistant Junie

L’onglet **Junie assistant** aide les débutants à décrire leur partie (solo, duo, temps disponible) et à comprendre les réglages. Installez Junie avec le bouton proposé si nécessaire, puis connectez votre compte JetBrains depuis le lien officiel. Junie CLI s’exécute sur la machine du panneau, sans fenêtre console ; Internet et un accès à Junie Lite sont nécessaires. Les conditions et quotas sont ceux de votre compte JetBrains.

Le modèle reçoit votre demande, la carte, la présence éventuelle de mods et les réglages guidés. Le panneau n’ajoute aucun mot de passe, adresse IP, nom de serveur, chemin local ou journal. Ne saisissez pas de secret dans la demande. L’agent utilise exclusivement Junie Lite, sans accès aux INI, au terminal ou aux outils MCP par le pont du panneau. Les recherches web restent possibles. Il ne s’agit pas d’un bac à sable Windows : le CLI installé s’exécute avec les droits de votre session.

Chaque proposition explique ses changements. Rust contrôle les clés, types et limites, puis calcule les estimations existantes. **Prepare this proposal as a draft** ouvre les curseurs sans écrire sur disque. Vérifiez puis enregistrez lorsque le serveur est arrêté ; les sauvegardes et contrôles habituels s’appliquent. Une modification des fichiers ou du profil invalide la proposition. L’interface et les demandes d’exemple existent en anglais, français et espagnol ; la réponse est demandée dans la langue active.

Pour une connexion JetBrains depuis un autre PC, le formulaire accepte le retour localhost uniquement s’il correspond à la connexion en cours. **Stop Junie for this panel** arrête les processus Junie du panneau et sa reconnexion automatique, sans déconnecter les autres applications du compte. Le programme ne lance aucune installation ou connexion Junie tant que vous ne l’avez pas demandée.

Tests de parcours : `node tests/junie-integration.cjs` utilise un faux CLI compilé depuis `tests/junie-fixture.rs`, un profil et des données isolés, sans compte ni serveur ARK. `--real` utilise le Junie installé pour tester une demande fictive ; il ne faut pas exécuter ces deux modes simultanément (même port de test).

### Version 2.0.0

- Un seul réglage **Niveau maximum des dinos sauvages** remplace les deux curseurs de difficulté et la case de difficulté forcée dans l’éditeur guidé. Le chargement lit les anciens INI sans les modifier. À l’enregistrement de ce réglage, le panneau écrit les paramètres natifs correspondants et désactive la difficulté forcée concurrente. Les estimations Tek et Wyvernes/Rock Drakes restent affichées sous le curseur.
- La difficulté affecte également la qualité du butin et certains équilibrages de combat : le réglage l’indique. Les dinos déjà apparus ne sont pas remplacés automatiquement.
- Choix **English (default)**, **Français**, **Español** dans les paramètres. L’anglais est le choix par défaut, y compris pour les anciens paramètres sans langue. La préférence est enregistrée sur l’hôte et s’applique sans recharger la page. Les brouillons sont conservés lors du changement.
- Les menus, réglages guidés, estimations, messages courants et formats de date/nombre sont localisés. Les noms de serveurs, clés techniques, valeurs INI, commandes et journaux bruts gardent leur contenu original. Le catalogue local est dans `web/translations.json` ; aucune API de traduction externe n’est utilisée.

### Version 1.9.0

Un onglet **Tailscale** donne accès au site officiel, à un QR code de téléchargement généré localement en Rust, aux IP détectées et aux adresses de jeu avec leurs ports. Le QR ne contient ni clé du panneau, ni invitation au tailnet. L’installation et la connexion de l’appareil se font dans Tailscale.

La flèche de la liste des serveurs lancés ouvre le menu de connexion. Le champ et les suggestions affichent l’adresse complète avec le port de jeu du profil. Une adresse saisie sans port reçoit ce port automatiquement ; un autre port est refusé pour éviter de rejoindre le port RCON ou une autre instance. Les estimations restent directement sous les curseurs, comme dans la version 1.8.1.

### Version 1.8.1

Les estimations sont affichées uniquement sous le réglage concerné et se recalculent lorsque son curseur ou sa valeur change. Le bloc récapitulatif « Exemples dynamiques » est supprimé. Les références de récolte et d’endurance sont placées auprès de leurs réglages ; les alertes restent intégrées aux estimations. La difficulté de base indique explicitement quand une surcharge de difficulté rend son curseur sans effet sur le plafond.

### Version 1.8.0

- Disponibilité sans lancer le jeu : contrôle du processus ARK, du port UDP appartenant à ce processus, puis de l’annonce de disponibilité dans le journal ou d’une réponse RCON. RCON n’est plus obligatoire pour afficher un serveur prêt. Un bouton **Tester le serveur** actualise le diagnostic. La joignabilité depuis un autre ordinateur reste distincte du contrôle local.
- Détection native Windows de l’adaptateur Tailscale, y compris lorsqu’il manque dans les compteurs réseau. L’adresse `100.x.x.x` est choisie par défaut avec le port de jeu du profil ; une adresse saisie explicitement reste conservée.
- 91 réglages guidés, dont les gains par point du joueur et des dinos, les bonus d’apprivoisement et les cases de vitesse joueur/volants. Un bouton prépare les deux autorisations nécessaires à ASA.
- Exemples dynamiques calculés en Rust : plafond sauvage selon carte/difficulté, Rex 150 pour l’apprivoisement, temps de reproduction/incubation/maturation, soins et alerte pour atteindre 100 % d’empreinte. Exemple de récolte avec référence personnalisable. Les calculs restent consultatifs et ne sauvegardent pas les brouillons.

Les formules, sources et limites sont décrites dans [docs/calculations.md](docs/calculations.md).

### Correctif 1.7.2

Lost Colony requiert désormais une marge minimale de 16 Gio de mémoire virtuelle disponible au lancement, contre 8 Gio pour les autres cartes. Ce contrôle couvre mieux le pic de chargement observé ; il ne garantit pas la capacité de toutes les configurations et mods.

Après téléchargement et vérification d’une mise à jour du panneau, le superviseur redémarre automatiquement le panneau. Les processus ARK restent actifs ; il n’est plus nécessaire de cliquer une seconde fois sur Redémarrer. En cas d’échec de téléchargement ou de vérification, aucun redémarrage n’est déclenché. Une mise à jour du panneau ne redémarre pas Windows.

Lorsqu’un processus ARK lancé par le panneau s’arrête, son code de sortie et l’heure sont ajoutés aux diagnostics. Le panneau n’envoie aucun arrêt lorsque le serveur devient prêt. Si Windows épuise sa mémoire virtuelle, un changement de code ne peut pas maintenir le jeu en fonctionnement : vérifiez le fichier d’échange Windows.

### Correctif 1.7.1

La collecte des performances évite désormais les informations complètes de tous les processus : seuls les processus ARK sont mesurés en détail, et les contrôles d’identité ciblent le PID concerné. Le nombre de threads du panneau est limité. Avant un lancement, Windows doit disposer d’au moins 8 Gio de mémoire virtuelle disponible (marge minimale ; cartes et mods peuvent demander davantage). Sinon, le panneau affiche une erreur au lieu de lancer un serveur supplémentaire. Un épuisement global de la mémoire virtuelle Windows peut toujours fermer des applications : libérez de la mémoire ou augmentez le fichier d’échange Windows si nécessaire.

Le bouton **Stats du serveur** ouvre directement **Configuration INI**. Les statistiques restent accessibles dans leur onglet.

Panneau web indépendant pour gérer des serveurs **ARK: Survival Ascended sur Windows**. Le service, les opérations système, RCON, les sauvegardes et les mises à jour sont écrits en **Rust**. L’interface HTML/CSS/JavaScript est intégrée au binaire : aucun serveur Node.js, Python ou outil de compilation n’est nécessaire sur une installation utilisateur.

## Installer la V1

1. Télécharger `ark-server-panel-install.zip` dans les [publications GitHub](https://github.com/oxo140/ark-server-panel/releases).
2. Extraire l’archive dans un dossier conservé sur la machine Windows qui héberge ARK.
3. Ouvrir **Ouvrir ARK Panel.vbs**. Au premier lancement, le script récupère la dernière publication Windows x64 et contrôle son empreinte SHA-256. Le programme ouvre ensuite le navigateur sur `http://127.0.0.1:3080`.
4. Dans **Paramètres & mises à jour**, utiliser **Vérifier SteamCMD** pour une installation existante ou **Télécharger SteamCMD** pour installer l’outil officiel Valve. Le bouton **Installer / mettre à jour** d’un serveur effectue cette vérification lui aussi et propose le téléchargement si nécessaire.
5. Ajouter un profil : un dossier distinct par serveur, une carte et des ports distincts. Cliquer sur **Installer / mettre à jour**, suivre les journaux, puis démarrer le serveur lorsque SteamCMD a terminé avec succès.

Pour reprendre un serveur existant, créer un profil pointant vers son dossier racine contenant `ShooterGame`. La création du profil ne modifie pas ses fichiers. Ne pas cliquer sur l’installation si vous souhaitez uniquement l’importer.

L’exécutable Rust travaille en arrière-plan : l’administration se fait entièrement dans le navigateur. Fermer l’onglet n’arrête pas les serveurs. Le démarrage automatique avec Windows et l’installation comme service Windows ne sont pas inclus dans cette V1.

## Fonctions présentes

- Profils multiples avec contrôle des conflits de ports et des dossiers partagés.
- Lancement d’ARK, détection des processus correspondant au chemin du serveur, récupération de leur identité après redémarrage du panneau.
- Installation et validation via SteamCMD, état de l’opération et consultation des journaux.
- Console RCON et demande d’arrêt avec `SaveWorld`, puis `DoExit`. Aucun arrêt forcé automatique.
- Édition brute de `Game.ini` et `GameUserSettings.ini` en UTF-8, conservation des clés répétées et inconnues, détection des modifications concurrentes, copie préalable et écriture par remplacement atomique.
- Éditeur guidé de 33 réglages : curseurs, valeurs numériques précises et interrupteurs, regroupés par thème. Seuls les champs modifiés sont écrits ; une erreur sur le second fichier entraîne la restauration du premier.
- Préréglages **Solo PvE confort** et **Duo PvE équilibré**, préparés en brouillon et ajustables avant enregistrement.
- Noms lisibles pour les dix cartes ASA disponibles au 23 novembre 2026, avec option de carte personnalisée et conservation de l’identifiant technique au lancement.
- Sauvegarde du dossier `ShooterGame/Saved` complet, uniquement serveur arrêté, avec contrôle SHA-256 de chaque fichier. Les sauvegardes sont des dossiers, sans compression dans la V1.
- Restauration avec contrôle d’intégrité et conservation de l’ancien dossier Saved sous un autre nom.
- Vérification des versions GitHub au démarrage et toutes les douze heures ; téléchargement et activation manuels depuis le panneau.

## RCON et configuration

### Réglages portables et planification

Dans **Stats du serveur → Configuration INI**, **Exporter mes réglages** télécharge un profil JSON des paramètres guidés enregistrés. **Importer un profil JSON** applique ce profil à un serveur arrêté, avec copie préalable et contrôle des modifications concurrentes. Les ports, adresses, mots de passe et clés INI inconnues ne sont pas transférés par ce profil.

**Lire un fichier INI / texte** accepte un fichier UTF-8 ou UTF-16 avec BOM et l’ouvre en brouillon. Vérifier le fichier cible (`Game.ini` ou `GameUserSettings.ini`), puis enregistrer serveur arrêté. En revenant aux réglages guidés, les curseurs reflètent les valeurs reconnues. Les clés inconnues restent accessibles dans l’éditeur texte.

Dans **Planification**, chaque serveur dispose d’options désactivées par défaut : sauvegarde toutes les N heures (2 par défaut), redémarrage quotidien et mise à jour ASA à une heure locale Windows. Le panneau doit continuer à fonctionner dans la zone de notification. Les tâches quotidiennes manquées sont exécutées au retour du panneau ; le premier intervalle de sauvegarde commence à l’activation. Les dernières exécutions persistent après redémarrage du panneau.

Pour un serveur actif, la maintenance diffuse le message RCON chaque minute pendant le préavis (`{minutes}` est remplacé), envoie `SaveWorld` puis `DoExit`, attend la fin du processus, effectue la copie vérifiée et relance le serveur. Une mise à jour vérifie d’abord le build public ; elle interrompt le serveur uniquement si nécessaire et conserve une sauvegarde avant installation. Un arrêt non confirmé annule l’opération ; une mise à jour échouée conserve le serveur arrêté. Les sauvegardes restent sur disque sans purge automatique.

Les pastilles testent RCON toutes les quinze secondes : vert si `ListPlayers` répond, orange pendant les quinze premières minutes de démarrage ou la maintenance, bleu pendant SteamCMD et rouge si arrêté ou sans réponse après ce délai. Le test RCON est local ; la connexion effective depuis un PC joueur dépend aussi de son accès réseau. L’onglet Stats affiche le PID, la mémoire, la durée et la réponse RCON du serveur.

Dans `ShooterGame/Saved/Config/WindowsServer/GameUserSettings.ini`, définir :

```ini
[ServerSettings]
RCONEnabled=True
RCONPort=27020
ServerAdminPassword=REMPLACER_PAR_UN_MOT_DE_PASSE
```

Utiliser le même port RCON que dans le profil. Le mot de passe est lu dans le fichier de configuration du serveur au moment de la commande ; le panneau ne le copie pas dans ses profils ni dans Git. L’éditeur INI montre le contenu complet aux administrateurs disposant de la clé d’accès.

Les cartes proposées sont The Island, Scorched Earth, The Center, Aberration, Extinction, Ragnarok, Valguero, Astraeos, Lost Colony et Genesis: Part 1. Les cartes non encore sorties sur ASA ne sont pas présentées comme disponibles. Pour une carte modée, choisir **Carte personnalisée / mod** et saisir l’identifiant fourni par son auteur. Le choix des identifiants de mods reste à la charge de l’administrateur ; le panneau ne fournit pas de catalogue CurseForge.

## Réglages guidés et préréglages PvE

Dans **Gérer → Configuration INI**, l’éditeur guidé charge automatiquement les valeurs des deux fichiers. Les champs absents affichent une base proposée ; ils ne sont pas ajoutés au fichier tant qu’ils ne sont pas modifiés. Le bouton **Édition texte INI** conserve l’accès aux options avancées et aux paramètres de mods. Les changements des deux modes sont relus lors du passage de l’un à l’autre.

| Base proposée | XP | Récolte | Apprivoisement | Éclosion / croissance |
| --- | --- | --- | --- | --- |
| Solo PvE confort | ×2 | ×3 | ×5 | ×30 |
| Duo PvE équilibré | ×1,5 | ×2 | ×3 | ×15 |

Les deux bases activent PvE, fixent la difficulté maximale à 5 et désactivent `bUseSingleplayerSettings` pour éviter l’empilement de bonus natifs. Elles ajustent aussi les intervalles de reproduction et de soins, la faim, la soif et le poids gagné par niveau. Les dégâts et résistances existants sont conservés. L’imprégnation reste dépendante de l’espèce et des temps de maturation : aucun préréglage ne garantit automatiquement 100 % pour tous les dinos.

Ces profils sont des propositions éditoriales inspirées de retours de joueurs, et non un consensus ni des réglages officiels. Les tendances retenues sont une accélération modérée de la récolte/progression et une réduction plus forte des temps d’attente. Sources : [discussion PvE solo et amis](https://www.reddit.com/r/ARK/comments/os2jzx/), [réglages ASA en petit groupe](https://www.reddit.com/r/ARK/comments/1quthy9/help_us_set_up_our_ark_survival_ascended_server/), [documentation des paramètres](https://ark.wiki.gg/wiki/Server_configuration).

## Installation SteamCMD

Le panneau vérifie d’abord le chemin enregistré, son propre dossier d’outils, `C:\SteamCMD`, un dossier voisin du programme et les emplacements du `PATH`. Un fichier doit être un exécutable Windows PE nommé `steamcmd.exe` ; sa simple présence ne suffit pas.

Si l’outil manque, le panneau propose son téléchargement HTTPS depuis [le serveur officiel Valve](https://steamcdn-a.akamaihd.net/client/installer/steamcmd.zip). Seul le membre racine `steamcmd.exe` est extrait, avec limite de taille, contrôle CRC de l’archive et contrôle du format PE. Ce contrôle n’est pas une vérification de signature Authenticode. L’outil est placé dans `%LOCALAPPDATA%\ArkServerPanel\tools\steamcmd` et son chemin est enregistré. Ses composants se mettent à jour au premier lancement.

L’installation de SteamCMD ne démarre pas celle d’ARK : une nouvelle confirmation est demandée pour le serveur choisi. Les commandes d’installation de serveur revérifient l’emplacement juste avant de lancer l’outil.

## Quatre serveurs sur une machine

Exemple de ports de profils, à adapter aux ports déjà utilisés :

| Serveur | Dossier | Port de jeu UDP | RCON TCP |
| --- | --- | --- | --- |
| Island | `C:\ARK\Island` | 7777 | 27020 |
| Scorched | `C:\ARK\Scorched` | 7787 | 27030 |
| Center | `C:\ARK\Center` | 7797 | 27040 |
| Aberration | `C:\ARK\Aberration` | 7807 | 27050 |

Les règles de pare-feu, les ports éventuellement supplémentaires utilisés par la version du jeu, les paramètres de cluster et la connexion réelle des joueurs doivent être vérifiés sur votre installation. Un processus actif ne prouve pas que le serveur est prêt ou joignable en jeu.

## Accès Tailscale

Utilisez **HTTPS privé** depuis les paramètres locaux, selon la procédure de la version 2.5.0 ci-dessus. `ARK_PANEL_BIND` reste compatible avec les anciennes installations pour le contrôle de démarrage, mais n’autorise plus une connexion distante par mot de passe en HTTP. Le raccourci ouvre toujours l’adresse locale.

## GitHub et mises à jour

Le dépôt `oxo140/ark-server-panel` est **public**. Aucun jeton GitHub n’est demandé pour vérifier ou télécharger les publications. La V1 ne synchronise pas les sauvegardes ni les configurations vers GitHub.

Le panneau affiche séparément :

- la version et le SHA compilés dans le programme installé ;
- le commit actuel de `main` ;
- la dernière publication stable installable.

Une modification de `main` n’est pas automatiquement une nouvelle version utilisateur : une publication avec un tag est nécessaire. Le panneau récupère `release.json` et le binaire associés à cette publication, vérifie que le manifeste correspond au commit du tag, contrôle la taille et SHA-256, et prépare le fichier dans un nouveau dossier. Après clic sur **Redémarrer le panneau**, le superviseur lance le nouveau programme et vérifie son identité de démarrage et son SHA via `/health`. Si son démarrage échoue, la version précédente est relancée. Les processus ARK sont conservés ; les opérations SteamCMD et de fichiers bloquent la mise à jour du panneau.

Les empreintes protègent contre un téléchargement incomplet ou différent du manifeste, pas contre une compromission du compte GitHub qui publie la version. Pas de signature de code Windows dans cette V1. En cas d’erreur réseau, de dépôt inexistant, de publication absente ou de quota GitHub épuisé, le panneau affiche une erreur, sans déclarer l’installation à jour.

## Données et limites de la V1

Dossier par défaut : `%LOCALAPPDATA%\ArkServerPanel`. `ARK_PANEL_DATA` permet de choisir un autre dossier avant lancement. Il doit être distinct des dossiers de serveurs. Sauvegarder ce dossier séparément du programme.

Les sauvegardes, versions téléchargées, copies INI et anciens dossiers Saved ne sont pas supprimés automatiquement. Prévoir l’espace disque et la rétention manuellement. Ne pas lancer un serveur avec un outil extérieur pendant une sauvegarde ou une restauration. Une fermeture brutale de Windows peut interrompre une opération ; seules les sauvegardes avec un marqueur `complete.json` et des empreintes valides sont restaurables.

La V1 n’inclut pas : planificateur, Discord, orchestration de plusieurs machines, assistant réseau, rotation automatique des journaux, gestionnaire de clusters ou catalogue des mods. Les contrôles de base sont testés avec des fichiers et services simulés ; une installation et une connexion ARK réelles restent nécessaires pour valider chaque environnement.

## Historique des performances et serveur en arrière-plan

Le tableau de bord conserve les dix dernières minutes du CPU, de la RAM et des débits disque/réseau de la machine hôte, avec une mesure toutes les deux secondes. Les courbes se consultent au survol ou avec les flèches du clavier. Le réseau historique cumule les interfaces ; le disque cumule les volumes. Il ne s’agit pas des ressources d’un seul processus ARK.

Les mesures sont enregistrées localement dans `metrics-history.json` toutes les dix secondes et rechargées au prochain lancement, en ne conservant que la fenêtre des dix dernières minutes. Le relevé fonctionne tant que le panneau est actif ; une interruption apparaît comme un trou dans la courbe.

Le serveur ARK se lance sans la fenêtre provoquée par `-log`. Ses sorties et son fichier `ShooterGame.log` restent accessibles dans **Gérer / terminal**. Ce comportement prend effet au prochain lancement du serveur ; la mise à jour du panneau n’arrête pas un serveur déjà actif.

## Mise à jour publique sans compte

Depuis la version 1.5, la mise à jour utilise directement la dernière publication publique et les références Git du dépôt. Elle ne consomme plus le quota de l’API REST GitHub. Le manifeste doit toujours correspondre au commit du tag, puis le fichier doit respecter la taille et SHA-256 annoncés avant activation.

Si une ancienne version est bloquée par une erreur 403, extraire le nouveau paquet d’installation puis lancer **Mettre a jour ARK Panel.vbs**. Ce raccourci télécharge uniquement le panneau et prépare son remplacement. Si le panneau est déjà ouvert, cliquer ensuite sur **Redémarrer le panneau** dans ses paramètres. Les contrôles d’opérations en cours et la conservation des données restent les mêmes.

## Développement

Prérequis : Rust stable et les outils C++ MSVC pour compiler sous Windows. Node.js est uniquement utile pour vérifier la syntaxe JavaScript ; il n’est pas requis à l’exécution.

```powershell
cargo test --locked
cargo fmt --check
cargo clippy --locked -- -D warnings
cargo build --release --locked
.\target\release\ark-server-panel.exe
```

`--serve` démarre le serveur sans superviseur, pour les tests. Les mises à jour depuis l’interface nécessitent le lancement normal supervisé.

Organisation : `src/model.rs` pour les profils et fichiers, `catalog.rs` pour les cartes, `config.rs` pour les réglages guidés et les écritures INI, `steamcmd.rs` pour la détection et le téléchargement de l’outil, `manager.rs` pour les processus et copies vérifiées, `rcon.rs` pour le protocole, `updates.rs` pour GitHub, `supervisor.rs` pour activation/retour arrière, `server.rs` pour l’API et `web/` pour l’interface intégrée.

## Publier une version

1. Mettre à jour la version dans `Cargo.toml`, puis `cargo check` pour actualiser `Cargo.lock`.
2. Exécuter les contrôles et publier les sources sur `main`.
3. Créer et pousser un tag correspondant, par exemple `v1.0.0`.

Le workflow GitHub Actions compile et teste sous Windows, puis publie le binaire, le manifeste avec SHA-256 et l’archive d’installation. Le SHA de la compilation provient de `github.sha`. Les données locales, jetons, dossiers de serveurs et outils de compilation ne font pas partie des sources publiées.

## SteamCMD, versions ASA et performances

Le sélecteur de dossier Windows permet de choisir un disque et un emplacement pour SteamCMD ou un serveur. Il s’ouvre sur la machine qui héberge le panneau, y compris lors d’un accès distant par Tailscale. **Installer SteamCMD** télécharge l’outil officiel Valve dans le dossier choisi puis l’initialise. Les tâches SteamCMD tournent sans fenêtre CMD. La progression et les diagnostics restent accessibles dans la page web.

Chaque serveur propose **Vérifier la version ASA**, sans télécharger les fichiers du jeu, puis une confirmation distincte pour appliquer la mise à jour. Le serveur doit être arrêté pour modifier ses fichiers. La comparaison utilise le Build ID Steam de la branche publique, différent du numéro de patch affiché en jeu ; une vérification récente est requise pour confirmer.

L’installation utilise `+login anonymous +app_update 2430930 validate` : l’application dédiée ASA est accessible sans compte Steam possédant le jeu. Source : [Dedicated Server Setup](https://ark.wiki.gg/wiki/Dedicated_Server_Setup).

Le tableau de bord relève toutes les deux secondes le CPU, la mémoire, l’espace et les débits des disques, ainsi que les débits réseau de la machine Windows hôte. Les interfaces réseau sont sélectionnables ; un total incluant une interface VPN peut compter plusieurs fois le même trafic. Le lancement ouvre les journaux du serveur ; un processus actif ne garantit pas encore une connexion en jeu.


## Zone de notification et démarrage Windows

Une icône ARK apparaît près de l’horloge Windows (éventuellement dans les icônes masquées). Un double-clic ou le menu **Ouvrir ARK Server Panel** rouvre le navigateur. **Quitter le panneau** conserve les processus ARK ; la fermeture est refusée pendant une opération de fichiers ou SteamCMD. L’icône est recréée après un redémarrage d’Explorer ou une mise à jour du panneau.

Dans les paramètres, **Activer le démarrage automatique** ajoute un script appartenant au panneau dans le dossier Démarrage de l’utilisateur Windows. Il relance le panneau en arrière-plan à l’ouverture de session, avec les mêmes données, adresse et port, sans ouvrir le navigateur. Le bouton inverse retire cette entrée. Les serveurs ARK continuent à être lancés manuellement. Cette fonction utilise Windows Script Host et ne demande pas de droits administrateur.

La vérification de version ASA ne télécharge pas les fichiers du serveur. La barre reste animée tant que Steam ne fournit pas de mesure ; elle affiche le build public à la fin. Pour une installation ou validation, le pourcentage provient des lignes de progression SteamCMD et concerne l’étape en cours. Les détails techniques sont ouverts par défaut et restent repliables sous **Afficher les diagnostics détaillés**.


## Rejoindre un serveur et favoris

La carte du serveur affiche sa progression SteamCMD. **☆ Favori** conserve un favori dans le panneau ; les favoris passent en premier et un filtre est disponible dans Serveurs. Ces favoris ne sont pas écrits dans Steam ni dans le jeu.

La commande `open IP:port` est affichée sous le port de jeu de chaque carte et peut être copiée. L’adresse Tailscale détectée est proposée par défaut ; le port RCON ne sert jamais à rejoindre le jeu.

**Rejoindre** envoie au Steam du PC qui ouvre la page un lancement de l’application ASA 2399830 avec -ExecCmds="open IP:port". Cela s’appuie sur les arguments de console Unreal ; le lancement et l’adhésion automatique au serveur dépendent du client ASA et ne constituent pas une vérification de joignabilité. En secours, copiez open IP:port depuis le dialogue et collez-le dans la console ASA après activation de l’accès console dans le jeu. La connexion réelle, les mods et les serveurs protégés par mot de passe doivent être vérifiés en jeu.


## Mesures par serveur et SteamCMD parallèle

Les cartes des serveurs actifs affichent le CPU (part de la puissance totale de l’hôte), la RAM et les débits d’entrées/sorties de leur processus, relevés toutes les deux secondes et associés au PID et à son heure de création. Sous Windows, les compteurs d’E/S ne sont pas une mesure exclusive du disque physique. Le réseau reste mesuré globalement en haut de la page.

Chaque profil utilise sa propre instance dans `steamcmd-workers`, avec caches et fichiers de travail séparés. Les composants de SteamCMD peuvent se mettre à jour au premier lancement de chaque instance. Les données Steam personnelles et les dossiers `steamapps` ne sont pas dupliqués. Une seule opération peut modifier un serveur à la fois ; plusieurs profils distincts peuvent travailler en parallèle.

Les boutons Lancer, Vérifier ASA et Confirmer la mise à jour ne déclenchent plus l’ouverture des statistiques. Un surveillant Rust masque les fenêtres appartenant au processus ARK identifié par le panneau, sans fermer le serveur ni déplacer les fenêtres des autres applications.
