// Lazily extend a list of (optionally stretched) MD5 hashes using worker threads; a key is an index whose
// first triple char appears five times in a row in one of the next 1000 hashes.
const { Worker, isMainThread, parentPort, workerData } = require("worker_threads");
const crypto = require("crypto");
const fs = require("fs");
const os = require("os");

const md5hex = (s) => crypto.createHash("md5").update(s).digest("hex");

if (!isMainThread) {
  // worker: compute [start, end) hashes, reply with per-hash {t: triple char or "", q: string of quint chars}
  const salt = workerData.salt;
  parentPort.on("message", ({ start, end, stretch }) => {
    const res = [];
    for (let i = start; i < end; i++) {
      let d = md5hex(salt + i);
      for (let k = 0; k < stretch; k++) d = md5hex(d);
      const m = d.match(/(.)\1\1/);
      let q = "";
      for (const mm of d.matchAll(/(.)(?=\1\1\1\1)/g)) q += mm[1];
      res.push(m ? m[1] + ":" + q : ":" + q);
    }
    parentPort.postMessage(res);
  });
} else {
  const salt = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
  const nw = Math.min(os.cpus().length, 48);
  const workers = Array.from({ length: nw }, () => new Worker(__filename, { workerData: { salt } }));
  const ask = (w, start, end, stretch) =>
    new Promise((resolve) => { w.once("message", resolve); w.postMessage({ start, end, stretch }); });

  async function nthKey(stretch, want) {
    const infos = [];
    let keys = 0;
    const block = 2048;
    for (let i = 0; ; i++) {
      while (infos.length < i + 1001) {
        const s0 = infos.length, per = Math.ceil(block / nw);
        const parts = await Promise.all(workers.map((w, k) =>
          ask(w, s0 + k * per, s0 + Math.min(block, (k + 1) * per), stretch)));
        for (const p of parts) for (const x of p) infos.push(x);
      }
      const t = infos[i][0];
      if (t && infos.slice(i + 1, i + 1001).some((x) => x.slice(2).includes(t))) {
        if (++keys === want) return i;
      }
    }
  }

  (async () => {
    console.log(await nthKey(0, 64));
    console.log(await nthKey(2016, 64));
    workers.forEach((w) => w.terminate());
  })();
}
