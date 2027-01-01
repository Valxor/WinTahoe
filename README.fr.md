<p align="center">
  <img src="assets/readme/banner.fr.png" alt="WinTahoe : un nouveau style pour votre Windows" width="100%">
</p>

<p align="center">
  Windows 11 au style <b>macOS Tahoe</b> : une barre des menus, un Dock en verre,<br>
  et les apps de Windows refaites dans le même style. Tout est écrit en Rust.
</p>

<p align="center">
  <a href="https://github.com/Valxor/WinTahoe/releases/latest"><img src="assets/readme/download.fr.png" alt="Télécharger pour Windows 11" height="46"></a>
</p>

<p align="center">
  <a href="https://github.com/Valxor/WinTahoe/releases/latest"><img src="https://img.shields.io/github/v/release/Valxor/WinTahoe?label=version&color=0a84ff&labelColor=1c1c1e" alt="Dernière version"></a>
  <img src="https://img.shields.io/badge/Windows%2011-x64-0a84ff?labelColor=1c1c1e" alt="Windows 11, x64">
  <img src="https://img.shields.io/badge/langues-15-0a84ff?labelColor=1c1c1e" alt="15 langues">
  <a href="#crédits-et-licence"><img src="https://img.shields.io/badge/licence-MIT%20%2F%20Apache%202.0-0a84ff?labelColor=1c1c1e" alt="Licence MIT ou Apache 2.0"></a>
</p>

<p align="center">
  <a href="#les-apps">Les apps</a> &nbsp;·&nbsp;
  <a href="#installer">Installer</a> &nbsp;·&nbsp;
  <a href="#revenir-au-windows-dorigine">Revenir en arrière</a> &nbsp;·&nbsp;
  <a href="#questions-fréquentes">Questions</a> &nbsp;·&nbsp;
  <a href="#compiler">Compiler</a> &nbsp;·&nbsp;
  <a href="README.md">English</a>
</p>

<br>

<p align="center">
  <img src="screenshots/desktop.png" alt="Le bureau de WinTahoe : barre des menus, fenêtres et Dock" width="100%">
</p>

## Ce que ça change

| Dans Windows | Avec WinTahoe |
|:---|:---|
| Barre des tâches | Une **barre des menus** en haut et un **Dock** en bas |
| Explorateur de fichiers | **Winder** |
| Menu Démarrer et recherche | Une **recherche** au milieu de l'écran, avec la touche Windows |
| Paramètres | **Réglages** |
| Gestionnaire des tâches | **Moniteur** |
| Pointeur de la souris | Le **pointeur de macOS**, ou celui de Windows |
| Icônes des apps | Des **icônes macOS** pour 430 apps connues, la même forme pour les autres, ou vos propres images |
| Messages, « Ouvrir » et « Enregistrer sous » de nos apps | Des **alertes et panneaux** dans le style de WinTahoe |
| Éteindre et Redémarrer | La même chose, plus un **arrêt programmé** (jour et heure) et un **redémarrage automatique** toutes les X heures |
| Bloc-notes, Calculatrice, Éditeur du Registre, Photos | Les mêmes, dans le style de WinTahoe |
| *Nouveau* | **Disque**, pour voir ce qui prend de la place |
| *Nouveau* | **Raccourcis**, pour changer les raccourcis clavier |

## Les apps

<h3 align="center">Winder</h3>
<p align="center">Vos fichiers, avec des onglets, « Ouvrir avec » (une seule fois ou toujours) et l'ajout au Dock. Un dossier peut avoir sa couleur et son emoji.</p>
<p align="center"><img src="screenshots/winder.png" alt="Winder, le gestionnaire de fichiers" width="820"></p>

<h3 align="center">Icônes des apps</h3>
<p align="center">430 apps connues ont une vraie icône macOS, dans le Dock, sur le bureau et dans la recherche. Les autres prennent la même forme.</p>
<p align="center"><img src="screenshots/icons.png" alt="78 des icônes d'apps" width="820"></p>

<h3 align="center">Moniteur</h3>
<p align="center">Processeur, mémoire, disques, réseau, carte graphique et températures en un coup d'œil.</p>
<p align="center"><img src="screenshots/monitor.png" alt="Moniteur, le gestionnaire des tâches" width="820"></p>

<table>
  <tr>
    <td width="50%" align="center" valign="top"><img src="screenshots/search.png" alt="La recherche"><br><b>Rechercher</b><br>Apps, fichiers et dossiers, avec la touche Windows</td>
    <td width="50%" align="center" valign="top"><img src="screenshots/planned.png" alt="L'arrêt programmé et le redémarrage automatique"><br><b>Arrêt programmé</b><br>Ou un redémarrage toutes les X heures, avec une minute pour annuler</td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top"><img src="screenshots/alerts.png" alt="Les alertes"><br><b>Alertes</b><br>Chaque message a une icône selon son type</td>
    <td width="50%" align="center" valign="top"><img src="screenshots/files.png" alt="Le panneau Ouvrir"><br><b>Ouvrir et enregistrer</b><br>Nos propres panneaux pour les fichiers, dossiers, couleurs et polices</td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top"><img src="screenshots/settings.png" alt="Réglages"><br><b>Réglages</b><br>Couleurs, Dock, fonds d'écran et Windows</td>
    <td width="50%" align="center" valign="top"><img src="screenshots/photos.png" alt="Photos"><br><b>Photos</b><br>Une visionneuse simple qui laisse la place à l'image</td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top"><img src="screenshots/shortcuts.png" alt="Raccourcis"><br><b>Raccourcis</b><br>Tous les raccourcis clavier au même endroit</td>
    <td width="50%" align="center" valign="top"><img src="screenshots/installer.png" alt="L'installeur"><br><b>Installeur</b><br>Pour tout ajouter ou enlever</td>
  </tr>
</table>

## Installer

1. Télécharger `WinTahoe.exe` depuis la [dernière version](https://github.com/Valxor/WinTahoe/releases/latest). Il faut Windows 11 (x64).
2. L'ouvrir et accepter la demande d'administrateur.
3. Choisir **Complète** ou **Minimale**, puis ce qu'on veut installer.

| Choix | Ce que ça fait |
|:---|:---|
| **Minimale** | Installe WinTahoe et laisse les apps de Windows telles quelles |
| **Complète** | Ne propose plus la Calculatrice, Photos, le Bloc-notes et le Lecteur multimédia de Windows. Ils restent sur le PC et reviennent si on enlève WinTahoe |

> [!NOTE]
> Le programme n'est pas signé : Windows SmartScreen peut afficher un avertissement au premier lancement.

## Revenir au Windows d'origine

Ouvrir Réglages → Personnalisation → **Restaurer le thème Windows par défaut**, ou choisir « Désinstaller WinTahoe » dans l'installeur.

WinTahoe note les réglages de Windows avant de les changer et les remet en partant.

## Questions fréquentes

<details>
<summary><b>Comment cacher la barre du haut comme sur Mac ?</b></summary>
<br>

Clic droit sur un endroit vide de la barre, puis « Masquer automatiquement la barre des menus ». Elle revient quand la souris touche le bord de l'écran. La même option existe pour le Dock.

</details>

<details>
<summary><b>Comment changer la taille du Dock ?</b></summary>
<br>

Faire glisser le trait avant la Corbeille vers le haut ou vers le bas. Pour les icônes seules, utiliser les curseurs dans Réglages → Barre des tâches.

</details>

<details>
<summary><b>Comment retrouver le pointeur de Windows ?</b></summary>
<br>

Désactiver le pointeur macOS dans Réglages → Personnalisation.

</details>

<details>
<summary><b>Comment se passent les mises à jour ?</b></summary>
<br>

WinTahoe regarde toutes les 4 heures s'il y a une nouvelle version et le signale. Rien ne s'installe sans cliquer. La fenêtre de mise à jour montre les nouveautés, et la signature est vérifiée avant l'installation. WinTahoe ne reçoit pas les mises à jour de WinRust.

</details>

<details>
<summary><b>Où signaler un problème ?</b></summary>
<br>

Dans les [tickets de ce dépôt](https://github.com/Valxor/WinTahoe/issues), pas chez WinRust.

</details>

## Compiler

Il faut Rust 1.95 ou plus récent, avec les outils MSVC.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
```

L'installeur est créé dans `target\release\plugin-launcher.exe`. Pour participer, voir [CONTRIBUTING.md](CONTRIBUTING.md).

## Crédits et licence

WinTahoe est un fork de [WinRust](https://github.com/HuhDept/WinRust), créé par HuhDept et ses contributeurs. 288 des icônes d'apps viennent du [thème d'icônes MacTahoe](https://github.com/vinceliuice/MacTahoe-icon-theme) de Vince Liuice (GPL 3.0). Voir [CREDITS.md](CREDITS.md).

Le code est sous licence [MIT](LICENSE-MIT) ou [Apache 2.0](LICENSE-APACHE), au choix, comme WinRust.

<p align="center">
  <sub>WinTahoe n'est affilié ni à WinRust, ni à Apple, ni à Microsoft.<br>macOS est une marque d'Apple Inc. et Windows une marque de Microsoft.<br>Les noms et icônes des apps appartiennent à leurs propriétaires. Pour en faire retirer une, <a href="https://github.com/Valxor/WinTahoe/issues">ouvrez un ticket</a>.</sub>
</p>
