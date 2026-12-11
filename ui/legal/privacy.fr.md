Confidentialité — QrTools

Éditeur : Mr-Aurevo-X · Produit : QrTools

QrTools génère les QR codes sur votre ordinateur. Pas de compte, pas de statistiques, pas de télémétrie, pas de rapport de plantage. Mr-Aurevo-X n'a aucun serveur et ne reçoit rien de l'app.

1. Réseau
Une seule requête automatique, et seulement si « Vérifier les nouvelles versions sur GitHub » est activé dans À propos (activé par défaut) : peu après le démarrage, GET https://api.github.com/repos/Mr-Aurevo-X/QrTools/releases/latest. GitHub (Microsoft) reçoit votre adresse IP et les en-têtes habituels du moteur WebView2 (user agent, langue). Rien de ce que vous tapez, aucun identifiant.
Décochez l'option dans À propos : QrTools ne fait alors plus aucune requête de lui-même.
Les textes saisis, les fichiers importés et les QR codes produits ne sont jamais envoyés.
Liens cliqués, ouverts dans votre navigateur et soumis à la politique de ces sites : « Ouvrir sur GitHub » (github.com), « Discord » (discord.com). « Dons crypto » n'ouvre rien : l'adresse choisie est copiée dans le presse-papiers.

2. Ce qui est enregistré sur ce PC
- Langue et choix de vérification des versions (fichier partagé avec les autres apps Mr-Aurevo-X ; QrTools y lit aussi la couleur d'accent et le thème) : %LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json
- Version ignorée dans le bandeau de mise à jour : %LOCALAPPDATA%\Mr-Aurevo-X\QrTools-settings.json
- Cache du moteur WebView2 : %LOCALAPPDATA%\be.mraurevo.qrtools\
- Image envoyée à l'imprimante par « Imprimer » : %TEMP%\QrTools_<nombre>.png
- PNG et ZIP exportés : le fichier ou dossier que vous choisissez
- Texte, image ou adresse copiés : le presse-papiers Windows
QrTools ne garde pas d'historique des codes générés. La section « Chemins locaux » d'À propos liste ces emplacements.

3. Tout effacer
1) Désinstaller QrTools (Paramètres Windows › Applications) ou supprimer le QrTools.exe portable.
2) Supprimer %LOCALAPPDATA%\be.mraurevo.qrtools\ et %LOCALAPPDATA%\Mr-Aurevo-X\QrTools-settings.json.
3) Supprimer %LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json seulement si aucune autre app Mr-Aurevo-X ne l'utilise.
4) Supprimer les fichiers QrTools_*.png de %TEMP% et vos exports.

4. Contact
https://github.com/Mr-Aurevo-X/QrTools/issues (public) ; failles de sécurité : SECURITY.md (privé).
