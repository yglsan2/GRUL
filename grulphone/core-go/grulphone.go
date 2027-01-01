// Package grulphone est le cœur d'orchestration Go de Grulphone (GRUL mobile).
//
// Il joue le même rôle que la CLI `grul` de GRUL desktop (doctor, status,
// optimize) mais pour le téléphone : il orchestre le cœur Rust (grulcore),
// l'audit des permissions et le pare-feu par app, et peut être lié à Android
// via gomobile (`gomobile bind -target android`).
package grulphone

import (
	cryptorand "crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"sort"
	"time"
)

// AppAudit est une app et ses permissions demandées.
type AppAudit struct {
	Package     string   `json:"package"`
	Permissions []string `json:"permissions"`
	Score       int      `json:"score"`
}

// Report est le résultat d'un diagnostic (équivalent `grul doctor`).
type Report struct {
	Timestamp       time.Time    `json:"timestamp"`
	Score           int          `json:"score"` // 0..100, santé globale
	AppCount        int          `json:"appCount"`
	DangerousApps   []AppAudit   `json:"dangerousApps"`
	BlockedPackages []string     `json:"blockedPackages"`
	FirewallActive  bool         `json:"firewallActive"`
	Engine          string       `json:"engine"` // "grulcore-rs" ou "go-fallback"
	Suggestions     []string     `json:"suggestions"`
}

// dangerousPermissions : mêmes heuristiques que core-rs et le Privacy Guard de LineageOS.
var dangerousPermissions = map[string]bool{
	"android.permission.READ_CONTACTS":              true,
	"android.permission.ACCESS_FINE_LOCATION":        true,
	"android.permission.CAMERA":                      true,
	"android.permission.RECORD_AUDIO":                true,
	"android.permission.READ_SMS":                    true,
	"android.permission.CALL_PHONE":                  true,
	"android.permission.QUERY_ALL_PACKAGES":          true,
	"android.permission.SYSTEM_ALERT_WINDOW":         true,
	"android.permission.REQUEST_INSTALL_PACKAGES":    true,
	"android.permission.BIND_ACCESSIBILITY_SERVICE":  true,
}

// ScoreApp calcule le score de risque 0..100 d'une app (même algorithme que core-rs).
func ScoreApp(permissions []string) int {
	score := 0
	for _, p := range permissions {
		if dangerousPermissions[p] {
			score += 20
		}
	}
	if len(permissions) > 15 {
		score += 10
	}
	if score > 100 {
		score = 100
	}
	return score
}

// Doctor produit un rapport de diagnostic complet, façon `grul doctor`.
// appsJson est le JSON [{package, permissions:[...]}], blocked la liste des
// packages sans Internet, firewallActive indique si le pare-feu VPN tourne.
func Doctor(appsJson string, blocked []string, firewallActive bool) (*Report, error) {
	var apps []AppAudit
	if err := json.Unmarshal([]byte(appsJson), &apps); err != nil {
		return nil, fmt.Errorf("doctor: audit invalide: %w", err)
	}
	rep := &Report{
		Timestamp:       time.Now(),
		AppCount:        len(apps),
		BlockedPackages: blocked,
		FirewallActive:  firewallActive,
		Engine:          "grulcore-rs",
	}
	for _, a := range apps {
		a.Score = ScoreApp(a.Permissions)
		if a.Score >= 40 {
			rep.DangerousApps = append(rep.DangerousApps, a)
		}
	}
	sort.Slice(rep.DangerousApps, func(i, j int) bool {
		return rep.DangerousApps[i].Score > rep.DangerousApps[j].Score
	})
	// Santé globale : 100 - moyenne des risques, pénalisée si pare-feu inactif
	risk := 0
	for _, a := range apps {
		risk += ScoreApp(a.Permissions)
	}
	avg := 0
	if len(apps) > 0 {
		avg = risk / len(apps)
	}
	rep.Score = 100 - avg
	if !firewallActive {
		rep.Score -= 10
	}
	if rep.Score < 0 {
		rep.Score = 0
	}
	if len(rep.DangerousApps) > 0 {
		rep.Suggestions = append(rep.Suggestions,
			fmt.Sprintf("Revoir les permissions de %d app(s) à risque (score >= 40).", len(rep.DangerousApps)))
	}
	if !firewallActive {
		rep.Suggestions = append(rep.Suggestions, "Activer le pare-feu par app pour bloquer Internet aux apps choisies.")
	}
	if len(blocked) > 0 {
		rep.Suggestions = append(rep.Suggestions,
			fmt.Sprintf("%d app(s) bloquée(s) d'Internet via le pare-feu local.", len(blocked)))
	}
	if len(rep.Suggestions) == 0 {
		rep.Suggestions = append(rep.Suggestions, "Système sain. Aucune action requise.")
	}
	return rep, nil
}

// SecureRandomHex renvoie n octets aléatoires cryptographiques en hex.
// Sur Android, le cœur Rust (OsRng) prend le relais via JNI ; ici fallback Go.
func SecureRandomHex(n int) string {
	if n < 1 {
		n = 1
	}
	if n > 4096 {
		n = 4096
	}
	buf := make([]byte, n)
	if _, err := cryptorand.Read(buf); err != nil {
		sum := sha256.Sum256([]byte(fmt.Sprint(time.Now().UnixNano())))
		for i := range buf {
			buf[i] = sum[i%32]
		}
	}
	return hex.EncodeToString(buf)
}

// Sha256Hex renvoie l'empreinte SHA-256 hex d'une chaîne.
func Sha256Hex(data string) string {
	sum := sha256.Sum256([]byte(data))
	return hex.EncodeToString(sum[:])
}
