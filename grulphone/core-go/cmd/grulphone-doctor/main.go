// grulphone-doctor : CLI de diagnostic Grulphone, équivalent mobile de `grul doctor`.
//
// Usage :
//
//	grulphone-doctor -audit audit.json -blocked pkg1,pkg2 -firewall
package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"os"
	"strings"

	grulphone "github.com/yglsan2/GRUL/grulphone/core-go"
)

func main() {
	auditPath := flag.String("audit", "", "fichier JSON [{package, permissions:[...]}]")
	blockedFlag := flag.String("blocked", "", "packages bloqués d'Internet, séparés par des virgules")
	firewall := flag.Bool("firewall", false, "le pare-feu par app est actif")
	flag.Parse()

	appsJSON := "[]"
	if *auditPath != "" {
		data, err := os.ReadFile(*auditPath)
		if err != nil {
			fmt.Fprintln(os.Stderr, "lecture audit:", err)
			os.Exit(1)
		}
		appsJSON = string(data)
	}

	var blocked []string
	if *blockedFlag != "" {
		for _, p := range strings.Split(*blockedFlag, ",") {
			if t := strings.TrimSpace(p); t != "" {
				blocked = append(blocked, t)
			}
		}
	}

	rep, err := grulphone.Doctor(appsJSON, blocked, *firewall)
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}

	out, _ := json.MarshalIndent(rep, "", "  ")
	fmt.Printf("Grulphone Doctor — score %d/100 (%d apps analysées, moteur %s)\n\n%s\n",
		rep.Score, rep.AppCount, rep.Engine, out)
}
