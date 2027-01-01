package grulphone

import "testing"

func TestIsTrackerHost(t *testing.T) {
	cases := map[string]bool{
		"ads.doubleclick.net":       true,
		"www.google-analytics.com":  true,
		"connect.facebook.net":      true,
		"debian.org":                false,
		"example.com":               false,
		"notdoubleclick.net.evil.io": false,
	}
	for host, want := range cases {
		if got := IsTrackerHost(host); got != want {
			t.Errorf("IsTrackerHost(%q) = %v, want %v", host, got, want)
		}
	}
}

func TestFilterTrackers(t *testing.T) {
	urls := []string{
		"https://debian.org/",
		"https://ads.doubleclick.net/x",
		"http://example.com/page",
	}
	got := FilterTrackers(urls)
	if len(got) != 1 || got[0] != "https://ads.doubleclick.net/x" {
		t.Fatalf("FilterTrackers = %v", got)
	}
}
