// SiYuan - https://github.com/siyuan-note/siyuan
// Copyright (c) 2020-present, b3log.org
// SPDX-License-Identifier: AGPL-3.0-or-later

package util

import "testing"

func TestForkReleaseVersionOrdering(t *testing.T) {
	if Ver != "3.9.0.1" {
		t.Fatalf("Ver = %q, want 3.9.0.1", Ver)
	}
	if !IsReleaseVer("3.9.0.1") || !IsReleaseVer("3.9.0") || !IsReleaseVer("3.8.12.1") || IsReleaseVer("3.9.0-beta.1") {
		t.Fatal("unexpected release-version classification")
	}
	if got := CompareAppVer("3.9.0", "3.9.0.1"); got >= 0 {
		t.Fatalf("3.9.0 compared with 3.9.0.1 = %d, want negative", got)
	}
	if got := CompareAppVer("3.9.0.1", "3.9.1"); got >= 0 {
		t.Fatalf("3.9.0.1 compared with 3.9.1 = %d, want negative", got)
	}
	if got := CompareAppVer("3.8.12", "3.8.12.1"); got >= 0 {
		t.Fatalf("3.8.12 compared with 3.8.12.1 = %d, want negative", got)
	}
	if got := CompareAppVer("3.8.12.1", "3.8.13"); got >= 0 {
		t.Fatalf("3.8.12.1 compared with 3.8.13 = %d, want negative", got)
	}
	if got := CompareAppVer("3.8.9", "3.8.9.1"); got >= 0 {
		t.Fatalf("3.8.9 compared with 3.8.9.1 = %d, want negative", got)
	}
	if got := CompareAppVer("3.8.9.1", "3.8.9.2"); got >= 0 {
		t.Fatalf("3.8.9.1 compared with 3.8.9.2 = %d, want negative", got)
	}
	if got := CompareAppVer("3.8.9.2", "3.8.10"); got >= 0 {
		t.Fatalf("3.8.9.2 compared with 3.8.10 = %d, want negative", got)
	}
	if got := CompareAppVer("3.8.9.2", "3.8.9.2"); got != 0 {
		t.Fatalf("equal fork versions compared as %d", got)
	}
}
