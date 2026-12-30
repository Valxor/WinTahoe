# rs-du

Shows what takes up space on a drive, from the console. Installed with the menu bar and used by WinTahoe's own programs.

```
rs-du C: --top 20 --depth 3     the biggest folders and files
rs-du C: --json                 for scripts; warnings go to stderr
rs-du --clean                   lists caches and other junk, deletes nothing
rs-du --clean --apply           deletes what is safe or is made again by itself
```

- NTFS drives are read from the MFT, which takes seconds and needs administrator rights. ReFS, FAT and exFAT are walked folder by folder with normal rights.
- Sizes are those on the disk; `--logical` shows the logical ones.
- On NTFS a file with several hard links counts once. Junctions and symbolic links are not followed.
- `--apply --safe` takes only the safe items, `--apply --all` everything, `--ask` lets you choose. Large files and old downloads go to a quarantine (`X:\.rs-du-quarantine`) for 30 days.

## Limits

- The folder walk is slower than the MFT. It counts every hard link, and blocks shared by ReFS clones more than once.
- Folders without access are skipped with a warning and are not in the total.
- On NTFS, attribute lists are not parsed.
