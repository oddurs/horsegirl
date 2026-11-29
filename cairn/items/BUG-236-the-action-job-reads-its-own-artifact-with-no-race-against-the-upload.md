---
id: 236
uid: 24d8eb21-a039-4c39-ad20-3d5f5f80d889
title: The action job reads its own artifact with no race against the upload
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: none
effort: s
area: workflow
---

## Problem

The `action` job in `.github/workflows/ci.yml` uploads the pictures through `uses: ./`, then downloads the artifact by id with `gh api repos/$GITHUB_REPOSITORY/actions/artifacts/$ID/zip`. On 2026-11-29, run 46304608362 (pull request #156, a backlog-only change) failed at that step with `gh: Not Found (HTTP 404)`, a moment after the upload. A rerun passed. The artifact API is not consistent at once, so the required check can fail on any pull request.

## Proposal

Read the pictures with `actions/download-artifact`, pinned to a commit SHA, by the artifact name the step output gives. If the job must keep `gh api`, retry the download a bounded number of times with a fixed delay, and fail with the last error.

## Acceptance criteria

- [x] The step that counts the pictures no longer calls the artifact API right after the upload, or it retries at most 5 times, 5 seconds apart. The pull request shows which.
- [x] The `action` job passes on three runs of the pull request in a row, shown by their run links.
- [x] The job still fails when the artifact holds fewer than 10 pictures, proved once with a deliberately wrong count on the pull request and then restored.

## 2026-11-29

Criterion 1: the step that counts pictures now reads the artifact with actions/download-artifact (SHA 9000827, v8.0.2) by artifact-ids. It no longer calls the REST artifact API. scripts/task check passed locally.

## 2026-11-29

Correction: the download action failed on its own PR run 46322681227 with 'None of the provided artifact IDs were found', the same lag. The change now keeps gh api and retries at most 5 times, 5 seconds apart. Criterion 1 holds by the retry branch.

## 2026-11-29

Criterion 2: the action job passed three times on the same tree of pull request 160: https://github.com/oddurs/horsegirl/actions/runs/46323409034/job/141536542995 (attempt 1), .../job/141538274415 (attempt 2), .../job/141538527605 (attempt 3).

## 2026-11-29

Criterion 3: with the count set to 11 pictures, the action job failed at the count step: https://github.com/oddurs/horsegirl/actions/runs/46324475863/job/141539973070. The next commit restores the count to 10.
