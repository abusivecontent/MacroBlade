# Confidentialité de MacroBlade (KS MACRO)

Version Windows 0.2.2 de test du 27 décembre 2026

## Ce que l'application consulte

Tant qu'elle tourne, même réduite, l'application vérifie l'état des raccourcis d'activation, de masquage et d'arrêt. Lorsque vous choisissez un raccourci, elle recherche la première touche enfoncée tant que sa fenêtre est active. Échap annule cette opération. F8 arrête le moteur et demande la fermeture de l'application.

Pour sélectionner la fenêtre de jeu, le moteur consulte le chemin de l'exécutable au premier plan, son identifiant de processus et l'identifiant de la fenêtre. Il vérifie aussi certaines touches de modification pour éviter les raccourcis involontaires. Il ne conserve ni historique des fenêtres ni transcription de vos saisies.

## Ce qui reste sur le PC

Les réglages, les noms de profils et les codes des touches sont stockés en clair dans `%APPDATA%\KS\config.json`. Le même dossier peut contenir une sauvegarde `config.json.bak` et un fichier temporaire `config.json.tmp`. Le journal de l'interface garde en mémoire au plus 80 événements, dont les raccourcis que vous attribuez. Il disparaît à la fermeture.

L'import lit le fichier choisi. L'export écrit un profil JSON à l'emplacement choisi. Évitez les informations personnelles dans les noms de profils. Si Windows ou un autre logiciel synchronise ces dossiers, vos fichiers peuvent être copiés ailleurs.

## Communications et suppression

Cette version ne comporte ni service de télémétrie ni compte utilisateur. Le code de MacroBlade ne prévoit aucun transfert de ces informations à l'éditeur. Cette notice couvre uniquement l'application, hors boutique, paiement, assistance et services de Windows.

Pour supprimer les données locales, fermez l'application puis supprimez les trois fichiers indiqués s'ils existent, ainsi que vos exports éventuels. Le dossier KS peut contenir d'autres fichiers. Conservez ceux qui ne concernent pas MacroBlade.
