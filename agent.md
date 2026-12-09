# Agent notes

CodeCrafters「Build Your Own Git」的 Rust 实现。入口是 `src/main.rs`，对象读写在 `src/utility.rs`，clone / pack 解析在 `src/clone.rs`。本地用 `./your_program.sh`，不要在本仓库根目录对 `.git` 做破坏性操作。

## 对象格式

- 哈希是 `SHA1("{type} {len}\0" + content)`。打印用 40 位小写 hex，写进 tree 的是 20 字节原文。
- blob / tree 落盘路径：`.git/objects/{hash[0..2]}/{hash[2..]}`，内容是 zlib(`header + body`)。
- 写 tree 时类型必须是 `"tree"`。用 `"blob"` 去哈希同一段正文，打印值和磁盘路径会对不上，看起来像没写成功。
- tree 条目：`<mode> <name>\0<20 字节 SHA>`。目录 mode 是 `40000`（不是 `040000`）。`content` 用 `Vec<u8>`。
- 文件 mode：可执行 `100755`，否则 `100644`。blob 用 `fs::read` 的原始字节。

## write-tree（`utility.rs` 的 `walk_dir`）

- 没有 index，扫工作区，等价于 `git add .` 再 `write-tree`。跳过 `.git`。
- 排序：目录名比较时要当成带尾部 `/`。`foo/` 和 `foo.txt` 同时存在时，`foo.txt` 在前。普通 `sort_by_key(file_name)` 在名字互为前缀时会错。
- 空目录不要写进父 tree。根目录为空时仍写出空 tree 并返回哈希。
- 校验：`hello.txt` 内容 `hello\n` 的树哈希是 `aaa96ced2d9a1c8e72c56b253a0e2fe78393feb7`。

## clone

复现命令（不要换 URL，除非用户另给）：

```sh
./your_program.sh clone https://github.com/test/HelloWorld
```

Smart HTTP：

- GET `{url}/info/refs?service=git-upload-pack`
- POST `{url}/git-upload-pack`，`Content-Type: application/x-git-upload-pack-request`

不要 POST `/.git/git-upload-pack`，那会拿到 GitHub 的 HTML。

refs 第一行是 `001e# service=git-upload-pack\n`，下一行是 `0000` + pkt-len + 40 位 SHA。从换行后要跳过这 8 个字节再取 SHA（下标是 `find('\n') + 9`）。少跳一位会得到带前缀的非法 SHA，POST 返回 HTTP 400、body 为空。

## pack 解析（`src/clone.rs`）

响应在 `NAK\n` 之后才是 `PACK`。对象从 `PACK(4) + version(4) + count(4)` 之后开始，也就是换行后的 `pos + 12`。

对象头字节：`M TTT SSSS`。

- type：`(head >> 4) & 0b111`。`<<` / `>>` 优先级高于 `&`，`head & (0b111 << 4) >> 4` 实际是 `head & 7`。
- size 低 4 位是 `head & 0xf`。MSB 为 1 时继续读，续字节贡献 `(byte & 0x7f) << shift`，`shift` 从 4 起每次加 7。位移按续字节序号算，不要用绝对 `index`。

zlib 从 size 头结束处开始。`index` 要加上压缩流消耗的字节（`total_in()`），不是 `decompressed.len()`。第一个对象解压后 224 字节、压缩约 145 字节；按解压长度前进会指进 deflate 流中间，下一步报 `corrupt deflate stream`。

type：1 commit，2 tree，3 blob，4 tag，6 ofs-delta，7 ref-delta。这个仓库的 pack 不只有 commit。ref-delta（7）还没实现。
