# MacroBlade · Macro pour Blade Ball sur Roblox

Made by KS & ConanHunt

**Testée en jeu sur Blade Ball.** Le créateur du projet confirme que la macro fonctionne.

MacroBlade est une macro clavier pour **Blade Ball sur Roblox**, disponible sur Windows x64. Elle répète la touche choisie quand le lecteur Roblox est au premier plan. Elle ne vérifie pas quel jeu Roblox est ouvert. L’interface en français permet de régler la cadence, les raccourcis et les profils. Le programme fonctionne hors ligne, sans compte, publicité, télémétrie ni identifiant matériel.

![Interface de MacroBlade](https://raw.githubusercontent.com/abusivecontent/MacroBlade/main/apercu.png)

## Télécharger la version stable

Télécharge le ZIP Windows depuis les [versions officielles](https://github.com/abusivecontent/MacroBlade/releases/latest). Compare son empreinte SHA-256 avec celle de la version publiée avant de décompresser l’archive. Dans PowerShell, depuis le dossier du téléchargement, lance par exemple cette commande pour la version 0.2.2.

```powershell
Get-FileHash .\MacroBlade-0.2.2-win64.zip -Algorithm SHA256
```

L’exécutable est non signé. Lance `ks.exe` sans droits administrateur. Si Windows le bloque, garde les protections activées.

- **F8** arrête le moteur et ferme l’application. **F4** réduit ou restaure la fenêtre par défaut.
- En mode **Maintenir**, garde le bouton 5 de la souris enfoncé pour répéter E avec les réglages par défaut. Relâche-le pour arrêter.
- En mode **Basculer**, un premier appui démarre la répétition et un second l’arrête.
- Avec **Démarrer**, tu as dix secondes pour revenir au jeu.

Le moteur vérifie le chemin de l’exécutable et la fenêtre active avant d’envoyer les frappes. Un changement de fenêtre peut coïncider avec une frappe déjà envoyée. Arrête la macro avant de changer d’application.

Vérifie les règles du jeu avant toute utilisation. [Roblox interdit la triche](https://en.help.roblox.com/hc/en-us/articles/203312450-Cheating-and-Exploiting). Une utilisation considérée comme telle expose ton compte à des sanctions. Ce projet indépendant n’est pas affilié à Roblox.

## Compiler sous Windows

Installe Rust stable et les outils de compilation Visual Studio avec la prise en charge C++. Depuis la racine du dépôt, exécute les commandes suivantes.

```powershell
cd apps/macroblade
cargo test --locked --release
cargo build --locked --release
```

Le binaire se trouve dans `apps/macroblade/target/release/ks.exe`. Conserve l’arborescence du dépôt pour que la compilation trouve l’icône dans `data/assetskoni/favicon.png`. Les réglages restent dans `%APPDATA%\KS\config.json`. Consulte la [notice de confidentialité](https://github.com/abusivecontent/MacroBlade/blob/main/apps/macroblade/CONFIDENTIALITE.md).

## Contribuer

Ouvre une pull request en décrivant le changement et les tests effectués. Les tests et la compilation Windows s’exécutent sur chaque pull request. Pour signaler une vulnérabilité, utilise le [signalement privé GitHub](https://github.com/abusivecontent/MacroBlade/security/advisories/new). Ne joins aucun profil personnel ni secret.

## Licence

Le code de MacroBlade est publié sous [licence MIT](LICENSE). Conserve le texte de la licence et la mention de copyright dans les copies et redistributions. Les dépendances et polices conservent leurs licences respectives. Le dossier Licences du ZIP les détaille.
