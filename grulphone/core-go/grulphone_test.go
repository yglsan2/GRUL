package grulphone

import "testing"

func TestScoreAppClean(t *testing.T) {
	if got := ScoreApp([]string{"android.permission.INTERNET"}); got != 0 {
		t.Fatalf("score app propre = %d, want 0", got)
	}
}

func TestScoreAppDangerous(t *testing.T) {
	perms := []string{
		"android.permission.CAMERA",
		"android.permission.RECORD_AUDIO",
		"android.permission.ACCESS_FINE_LOCATION",
	}
	if got := ScoreApp(perms); got != 60 {
		t.Fatalf("score = %d, want 60", got)
	}
}

func TestScoreAppCapsAt100(t *testing.T) {
	perms := []string{
		"android.permission.CAMERA",
		"android.permission.RECORD_AUDIO",
		"android.permission.READ_SMS",
		"android.permission.CALL_PHONE",
		"android.permission.READ_CONTACTS",
		"android.permission.ACCESS_FINE_LOCATION",
	}
	if got := ScoreApp(perms); got != 100 {
		t.Fatalf("score = %d, want 100", got)
	}
}

func TestDoctorReport(t *testing.T) {
	audit := `[{"package":"com.example.a","permissions":["android.permission.INTERNET"]},
	          {"package":"com.example.b","permissions":["android.permission.CAMERA","android.permission.RECORD_AUDIO"]}]`
	rep, err := Doctor(audit, []string{"com.example.b"}, true)
	if err != nil {
		t.Fatal(err)
	}
	if rep.AppCount != 2 {
		t.Fatalf("AppCount = %d, want 2", rep.AppCount)
	}
	if len(rep.DangerousApps) != 1 || rep.DangerousApps[0].Package != "com.example.b" {
		t.Fatalf("DangerousApps = %+v", rep.DangerousApps)
	}
	if len(rep.Suggestions) == 0 {
		t.Fatal("expected suggestions")
	}
}

func TestSha256Hex(t *testing.T) {
	// SHA-256("abc") connu
	want := "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	if got := Sha256Hex("abc"); got != want {
		t.Fatalf("sha256(abc) = %s, want %s", got, want)
	}
}

func TestSecureRandomHex(t *testing.T) {
	got := SecureRandomHex(32)
	if len(got) != 64 {
		t.Fatalf("len = %d, want 64", len(got))
	}
	if SecureRandomHex(32) == got {
		t.Fatal("deux appels identiques : le RNG ne devrait pas se répéter")
	}
}
