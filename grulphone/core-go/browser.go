package grulphone

// Filtrage des trackers côté service OS (Go), même liste que core-rs :
// le navigateur Grulphone OS s'appuie dessus pour bloquer les requêtes.

var trackerDomains = []string{
	"doubleclick.net", "googlesyndication.com", "google-analytics.com",
	"analytics.google.com", "facebook.net", "connect.facebook.net",
	"adservice.google.com", "taboola.com", "outbrain.com", "criteo.com",
	"hotjar.com", "mixpanel.com", "amplitude.com", "scorecardresearch.com",
	"quantserve.com", "ads.yahoo.com",
}

// IsTrackerHost renvoie vrai si l'hôte est un domaine tracker connu.
func IsTrackerHost(host string) bool {
	h := normalizeHost(host)
	for _, t := range trackerDomains {
		if h == t || len(h) > len(t) && h[len(h)-len(t)-1:] == "."+t {
			return true
		}
	}
	return false
}

// FilterTrackers renvoie les URL dont l'hôte est un tracker.
func FilterTrackers(urls []string) []string {
	var out []string
	for _, u := range urls {
		host := hostOf(u)
		if IsTrackerHost(host) {
			out = append(out, u)
		}
	}
	return out
}

func normalizeHost(host string) string {
	h := host
	if len(h) >= 4 && h[:4] == "www." {
		h = h[4:]
	}
	// minuscules
	b := []byte(h)
	for i, c := range b {
		if c >= 'A' && c <= 'Z' {
			b[i] = c + 32
		}
	}
	return string(b)
}

func hostOf(rawURL string) string {
	rest := rawURL
	for i := 0; i < len(rest); i++ {
		if rest[i] == ':' && i+2 < len(rest) && rest[i+1] == '/' && rest[i+2] == '/' {
			rest = rest[i+3:]
			break
		}
	}
	if j := indexByte(rest, '/'); j >= 0 {
		rest = rest[:j]
	}
	if j := indexByte(rest, ':'); j >= 0 {
		rest = rest[:j]
	}
	return rest
}

func indexByte(s string, c byte) int {
	for i := 0; i < len(s); i++ {
		if s[i] == c {
			return i
		}
	}
	return -1
}
