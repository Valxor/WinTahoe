# WinTahoe

Français · [English](README.md)

Windows 11 au style **macOS Tahoe** : une barre des menus, un Dock en verre, et les apps de Windows refaites dans le même style. Tout est écrit en Rust.

> WinTahoe est un fork de [WinRust](https://github.com/HuhDept/WinRust), créé par HuhDept et ses contributeurs.

![Le bureau de WinTahoe](screenshots/desktop.png)

## Ce que ça change

| Dans Windows | Avec WinTahoe |
|---|---|
| Barre des tâches | Une **barre des menus** en haut et un **Dock** en bas. Les deux peuvent se cacher et revenir quand la souris touche le bord |
| Explorateur de fichiers | **Winder**, avec « Ouvrir avec » (une seule fois ou toujours) et l'ajout au Dock |
| Menu Démarrer et recherche | Une **recherche** au milieu de l'écran, avec la touche Windows |
| Paramètres | **Réglages** |
| Gestionnaire des tâches | **Moniteur** : processeur, mémoire, disques, réseau, carte graphique et températures |
| Bloc-notes, Calculatrice, Éditeur du Registre, Photos | Les mêmes, dans le style de WinTahoe |
| | **Disque**, pour voir ce qui prend de la place, et **Raccourcis**, pour changer les raccourcis clavier |

## Captures

| | |
|---|---|
| **Winder** ![Winder](screenshots/winder.png) | **Moniteur** ![Moniteur](screenshots/monitor.png) |
| **Réglages** ![Réglages](screenshots/settings.png) | **Photos** ![Photos](screenshots/photos.png) |
| **Raccourcis** ![Raccourcis](screenshots/shortcuts.png) | **Installeur** ![Installeur](screenshots/installer.png) |

## Installer

1. Télécharger `WinTahoe.exe` depuis la [dernière version](https://github.com/Valxor/WinTahoe_Update/releases/latest). Il faut Windows 11 (x64).
2. L'ouvrir et accepter la demande d'administrateur.
3. Choisir **Complète** ou **Minimale**, puis ce qu'on veut installer.

| | |
|---|---|
| **Minimale** | installe WinTahoe et laisse les apps de Windows telles quelles |
| **Complète** | ne propose plus la Calculatrice, Photos, le Bloc-notes et le Lecteur multimédia de Windows. Ils restent sur le PC et reviennent si on enlève WinTahoe |

Le programme n'est pas signé : Windows SmartScreen peut afficher un avertissement au premier lancement.

## Revenir au Windows d'origine

Réglages → Personnalisation → **Restaurer le thème Windows par défaut**, ou « Désinstaller WinTahoe » dans l'installeur. WinTahoe note les réglages de Windows avant de les changer et les remet en partant.

## Questions fréquentes

**Comment cacher la barre du haut comme sur Mac ?**
Clic droit sur un endroit vide de la barre, puis « Masquer automatiquement la barre des menus ». La même option existe pour le Dock.

**Comment se passent les mises à jour ?**
WinTahoe regarde une fois par jour s'il y a une nouvelle version et le signale. Rien ne s'installe sans cliquer. La fenêtre de mise à jour montre les nouveautés, et la signature est vérifiée avant l'installation. WinTahoe ne reçoit pas les mises à jour de WinRust.

**Où signaler un problème ?**
Dans les [tickets de ce dépôt](https://github.com/Valxor/WinTahoe/issues), pas chez WinRust.

## Compiler

Il faut Rust 1.95 ou plus récent, avec les outils MSVC.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
```

L'installeur est créé dans `target\release\plugin-launcher.exe`. Pour participer, voir [CONTRIBUTING.md](CONTRIBUTING.md).

## Crédits et licence

Voir [CREDITS.md](CREDITS.md). WinTahoe est sous licence [MIT](LICENSE-MIT) ou [Apache 2.0](LICENSE-APACHE), au choix, comme WinRust.

WinTahoe n'est affilié ni à WinRust, ni à Apple, ni à Microsoft. macOS est une marque d'Apple Inc. et Windows une marque de Microsoft.
