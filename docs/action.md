# The GitHub Action

The action checks every `.horse` and `.mmd` file in a repository and keeps the
SVG pictures as a workflow artifact. A workflow uses it in one line:

```yaml
      - uses: oddurs/horsegirl@v0.2.0
```

The line goes after `actions/checkout` in a job on a Linux or macOS runner:

```yaml
jobs:
  diagrams:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: oddurs/horsegirl@v0.2.0
```

## What it does

1. It installs the release that `version` names with `install.sh`, and checks
   the archive against `SHA256SUMS`.
2. It draws each `.horse` and `.mmd` file under `path`, in sorted order. It
   skips the directories `.git`, `node_modules` and `target`.
3. It uploads the pictures as the artifact `horsegirl-pictures`. A picture
   has the relative path of its file, with the extension `.svg`. A file with
   several `show` lines gives `<stem>-<lens>.svg` for each lens.

Each error and each warning becomes an annotation on its line, so GitHub shows
it in the pull request. A note goes to the log. A file with an error gives no
picture and fails the job, after every other file is drawn. The artifact still
holds the pictures of the other files.

Two files can give one picture path, such as `a.horse` and `a.mmd`. The first
file in sorted order keeps the picture. The second file gives an error and
fails the job.

A `.mmd` file is converted first. A warning of the conversion names a line of
the `.mmd` file. A diagnostic of the converted text names the `.mmd` file and
the line of the converted text, as `horsegirl convert FILE.mmd` prints it.

## Inputs

| Input | Default | Meaning |
| --- | --- | --- |
| `path` | `.` | The directory to search. |
| `version` | the latest release | The release to install, such as `v0.2.0`. A `.mmd` file needs `v0.2.0` or later. |
| `horsegirl` | none | The path to a binary that an earlier step built. When it is set, the action installs no release. |
| `artifact` | `horsegirl-pictures` | The name of the artifact. |

The output `pictures` is the number of SVG pictures in the artifact, and
`artifact-id` is the id of the artifact for the REST API.

horsegirl 0.1.0 has no `convert`. With that version and a `.mmd` file, the
action fails and names the version that the file needs.

The action needs `jq`, which the GitHub-hosted runners have. It does not
commit the pictures, so it needs no permission to write.
