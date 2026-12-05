// Day 22: part 1 wraps within the flat map. Part 2 folds the net into a cube: BFS over the 50x50 faces rolling a 3D
// frame (normal, right, down) from face to face; leaving a face, the neighbour is the face whose normal equals the
// direction of travel, and the position along the shared edge is matched via the edge's 3D direction.
#include <bits/stdc++.h>
using namespace std;

typedef array<int, 3> V;
struct Frame { V n, r, d; };

V neg(V v) { return {-v[0], -v[1], -v[2]}; }
V vecOf(const Frame& f, int k) { return k == 0 ? f.r : k == 1 ? f.d : k == 2 ? neg(f.r) : neg(f.d); }

vector<string> grid;
int H, W, N;
map<pair<int, int>, Frame> frames;
const int DR[4][2] = {{0, 1}, {1, 0}, {0, -1}, {-1, 0}};

bool inside(int r, int c) { return r >= 0 && r < H && c >= 0 && c < W && grid[r][c] != ' '; }

array<int, 3> stepFlat(int r, int c, int f) {
    int dr = DR[f][0], dc = DR[f][1], nr = r + dr, nc = c + dc;
    if (!inside(nr, nc)) {
        nr = r; nc = c;
        while (inside(nr - dr, nc - dc)) nr -= dr, nc -= dc;
    }
    return {nr, nc, f};
}

array<int, 3> stepCube(int r, int c, int f) {
    int nr = r + DR[f][0], nc = c + DR[f][1];
    if (inside(nr, nc)) return {nr, nc, f};
    Frame fm = frames[{r / N, c / N}];
    V travel = vecOf(fm, f);
    pair<int, int> target;
    for (auto& [k, g] : frames) if (g.n == travel) target = k;
    Frame gm = frames[target];
    int nf = -1;
    for (int k = 0; k < 4; k++) if (vecOf(gm, k) == neg(fm.n)) nf = k;
    V edge{};
    for (V v : {fm.r, neg(fm.r), fm.d, neg(fm.d)})
        if (v != travel && v != neg(travel)) { edge = v; break; }
    int lr = r % N, lc = c % N;
    int t = edge == fm.r ? lc : edge == neg(fm.r) ? N - 1 - lc : edge == fm.d ? lr : N - 1 - lr;
    int alongR = edge == gm.d ? t : N - 1 - t;
    int alongC = edge == gm.r ? t : N - 1 - t;
    int rr, cc;
    if (nf == 0) rr = alongR, cc = 0;
    else if (nf == 2) rr = alongR, cc = N - 1;
    else if (nf == 1) rr = 0, cc = alongC;
    else rr = N - 1, cc = alongC;
    return {target.first * N + rr, target.second * N + cc, nf};
}

int walk(const vector<string>& moves, bool cube) {
    int r = 0, c = grid[0].find('.'), f = 0;
    for (auto& tok : moves) {
        if (tok == "L") f = (f + 3) % 4;
        else if (tok == "R") f = (f + 1) % 4;
        else
            for (int i = 0; i < stoi(tok); i++) {
                auto [nr, nc, nf] = cube ? stepCube(r, c, f) : stepFlat(r, c, f);
                if (grid[nr][nc] == '#') break;
                r = nr; c = nc; f = nf;
            }
    }
    return 1000 * (r + 1) + 4 * (c + 1) + f;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line, pathLine;
    vector<string> rows;
    while (getline(in, line) && !line.empty()) rows.push_back(line);
    getline(in, pathLine);
    H = rows.size();
    for (auto& r : rows) W = max<int>(W, r.size());
    int tiles = 0;
    for (auto& r : rows) {
        r.resize(W, ' ');
        tiles += count_if(r.begin(), r.end(), [](char ch) { return ch != ' '; });
        grid.push_back(r);
    }
    N = (int)lround(sqrt(tiles / 6.0));
    vector<string> moves;
    for (size_t i = 0; i < pathLine.size();) {
        if (isdigit(pathLine[i])) {
            size_t j = i;
            while (j < pathLine.size() && isdigit(pathLine[j])) j++;
            moves.push_back(pathLine.substr(i, j - i));
            i = j;
        } else if (pathLine[i] == 'L' || pathLine[i] == 'R') moves.push_back(string(1, pathLine[i++]));
        else i++;
    }
    pair<int, int> start = {0, (int)grid[0].find_first_not_of(' ') / N};
    frames[start] = {{0, 0, 1}, {1, 0, 0}, {0, 1, 0}};
    vector<pair<int, int>> queue = {start};
    for (size_t h = 0; h < queue.size(); h++) {
        auto [fr, fc] = queue[h];
        Frame f = frames[{fr, fc}];
        struct Cand { int dr, dc; Frame nw; };
        Cand cands[4] = {{0, 1, {f.r, neg(f.n), f.d}}, {0, -1, {neg(f.r), f.n, f.d}},
                         {1, 0, {f.d, f.r, neg(f.n)}}, {-1, 0, {neg(f.d), f.r, f.n}}};
        for (auto& cd : cands) {
            pair<int, int> nb = {fr + cd.dr, fc + cd.dc};
            if (!frames.count(nb) && nb.first >= 0 && nb.second >= 0 && nb.first * N < H && nb.second * N < W && grid[nb.first * N][nb.second * N] != ' ') {
                frames[nb] = cd.nw;
                queue.push_back(nb);
            }
        }
    }
    printf("%d\n%d\n", walk(moves, false), walk(moves, true));
}
