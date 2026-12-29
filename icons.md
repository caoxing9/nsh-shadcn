# Icons

Every `icon` prop takes a built-in icon by name or any other image. The built-in ones are Lucide's, 98 of them:
`icon="git-branch"` in TSX, `.icon(Some(IconName::GitBranch))` in Rust.

`align-center`, `align-left`, `align-right`, `arrow-down`, `arrow-left`, `arrow-right`, `arrow-up`, `arrow-up-down`, `bell`, `bold`, `bot`, `calendar`, `check`, `chevron-down`, `chevron-left`, `chevron-right`, `chevron-up`, `chevrons-up-down`, `circle`, `circle-alert`, `circle-check`, `circle-help`, `code`, `copy`, `credit-card`, `download`, `ellipsis`, `external-link`, `eye`, `eye-off`, `file`, `folder`, `git-branch`, `grip-vertical`, `heart`, `house`, `image`, `inbox`, `info`, `italic`, `keyboard`, `loader`, `loader-circle`, `lock`, `log-out`, `mail`, `message-square`, `minus`, `octagon-x`, `panel-left`, `paperclip`, `plus`, `refresh-cw`, `search`, `send`, `settings`, `share`, `smile`, `sparkles`, `square`, `square-pen`, `star`, `terminal`, `trash-2`, `triangle-alert`, `underline`, `upload`, `user`, `x`, `calculator`, `arrow-up-right`, `badge-check`, `bookmark`, `cloud`, `folder-code`, `popcorn`, `slash`, `gallery-vertical-end`, `clock`, `file-code`, `file-text`, `file-warning`, `refresh-ccw`, `rotate-ccw`, `thumbs-down`, `thumbs-up`, `corner-down-left`, `audio-waveform`, `command`, `square-terminal`, `book-open`, `settings-2`, `frame`, `chart-pie`, `map`, `forward`, `globe`, `wrap-text`

For any other, add a set: `nsh add nsh-icon-lucide` (all of Lucide; Heroicons, Tabler, Phosphor and others exist too:
https://github.com/native-shell/nsh-icon). In TSX `import { Rocket } from "nsh-icon-lucide"` and `icon={Rocket}`; in Rust
`.icon(Some(Lucide::Rocket))`. An app's own SVG drawn with `currentColor` works too.
