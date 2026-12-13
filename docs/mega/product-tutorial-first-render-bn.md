# টিউটোরিয়াল: ইনস্টল থেকে প্রথম 3D রেন্ডার (RM-1953, বাংলা)

কোনো লুকানো ধাপ নেই। ইংরেজি সংস্করণ:
`product-tutorial-first-render.md`। বিস্তারিত:
`docs/INSTALLATION.md`, `docs/GETTING_STARTED.md`।

## ০. যা লাগবে

- Linux x86_64 (রিলিজ CLI টারবলের টার্গেট)। অন্য প্ল্যাটফর্মে
  সোর্স থেকে বিল্ড করুন; CI কভার না করা পর্যন্ত unverified ধরুন।
- Vulkan ড্রাইভার: আসল GPU ড্রাইভার, অথবা সফটওয়্যার রেন্ডারিংয়ের
  জন্য Mesa lavapipe (Debian/Ubuntu-তে `mesa-vulkan-drivers`)।
- FFmpeg + ffprobe — শুধু MP4 `export`/`assemble`-এর জন্য।
- ফ্রেম/আউটপুটের জন্য প্রায় ১ GB ফাঁকা জায়গা।

## ১. ইনস্টল

রিলিজ পথ: README থেকে লিংক করা releases পেজ থেকে Linux x86_64
CLI টারবল নামিয়ে আনপ্যাক করে `rustmotion` PATH-এ রাখুন। এডিটর
`.deb` আলাদা অ্যাসেট; AppImage থাকবে শুধু CI bundle ধাপ যুক্ত
করলে — রিলিজ তালিকা দেখে নিন, ধরে নেবেন না।

সোর্স পথ:

```sh
git clone https://github.com/turjaun985123/rustmotion-studio
cd rustmotion-studio
cargo run --release -p rm-cli -- --help
```

নিচের সব জায়গায় `rustmotion`-এর বদলে
`cargo run --release -p rm-cli --` চলবে।

## ২. উদাহরণ যাচাই (GPU লাগবে না)

```sh
rustmotion validate projects/examples/spinning-cube
```

stdout-এ প্রতি লাইনে একটি JSON অবজেক্ট, exit code 0 আশা করুন।
Exit code: 0 সফল, 2 usage/validation, 3 render/GPU, 4 I/O,
5 output verification, 6 encode। Validation ব্যর্থ হলে JSON-এ
ফিল্ডের নাম থাকবে — রেন্ডারার নয়, সেটাই ঠিক করুন।

## ৩. হেডলেস ৬০ ফ্রেম রেন্ডার

```sh
rustmotion render projects/examples/spinning-cube \
  --frames 0-59 --output output/spinning-cube
```

640x360, 30 fps। সফটওয়্যার অ্যাডাপ্টার বাধ্যতামূলক করতে
`--force-fallback-adapter` যোগ করুন (CI এটাই করে)। লগ ও
`render-manifest.json`-এ আসলে কোন অ্যাডাপ্টার ব্যবহৃত হয়েছে
তা লেখা থাকে — পড়ুন; পিক্সেল কোথা থেকে এল তার প্রমাণ এটাই।

## ৪. সিকোয়েন্স যাচাই

```sh
rustmotion verify-frames output/spinning-cube \
  --expect-count 60 --width 640 --height 360
```

সংখ্যা, মাপ, ফাঁকা-নয় ফ্রেম ও মোশন যাচাই হয়। সবুজ verify +
manifest-ই সবচেয়ে ছোট proof-carrying আর্টিফ্যাক্ট।

## ৫. টেমপ্লেট থেকে নিজের প্রজেক্ট

```sh
rustmotion template list
rustmotion template instantiate explainer-short \
  --dest projects/my-film --var title="বৃষ্টি কীভাবে হয়"
rustmotion validate projects/my-film
rustmotion preview projects/my-film --frame 15 --output preview.png
```

টেমপ্লেট ভ্যারিয়েবল টেক্সচুয়াল RON substitution
(`docs/TEMPLATES.md` দেখুন): `title`-এর ভিতরে ডাবল কোট রাখবেন না।
বাংলা শিরোনাম চলবে — সাবটাইটেল shaping-এর জন্য
`docs/SUBTITLES.md` দেখুন।

## ৬. MP4 এক্সপোর্ট (FFmpeg লাগবে)

```sh
rustmotion export projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --quality standard
```

ছোট মেশিনে (~6-8 GiB RAM) `--profile low-resource` যোগ করুন।

## ৭. সমস্যা হলে

- Vulkan অ্যাডাপ্টার নেই → `mesa-vulkan-drivers` ইনস্টল করে
  `--force-fallback-adapter` দিয়ে আবার চেষ্টা করুন।
  `docs/TROUBLESHOOTING.md` দেখুন।
- FFmpeg নেই → শুধু export/assemble-এ লাগে; render/verify-তে নয়।
- বাংলায় বাক্স (tofu) → bundled ফন্টের পথ ব্যবহৃত হচ্ছে না;
  `docs/SUBTITLES.md`-এর shaping অংশ দেখুন।
- Budget/cap refusal → ভুল resource মান exit 2 দেয়, এটাই নকশা;
  `docs/CLI_REFERENCE.md`-এর resource governance দেখুন।

## শেষ মানে

আপনার হাতে: validated প্রজেক্ট, ৬০টি verified ফ্রেম, অ্যাডাপ্টারের
নামসহ manifest, আর চাইলে MP4। RMScript, MCP, এডিটর, distributed
chunk — সব বড় workflow এই লুপের উপরই দাঁড়িয়ে।

সতর্কতা: CI প্রমাণ Mesa llvmpipe সফটওয়্যার Vulkan-এ; আসল GPU
(Vega 7) রেন্ডার ও real-display এডিটর এখনো unverified।
