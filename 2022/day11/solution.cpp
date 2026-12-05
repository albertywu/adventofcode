// Monkey business: simulate item throwing. p1: 20 rounds with worry // 3; p2: 10000 rounds, worry kept mod the product of all divisors.
#include <algorithm>
#include <fstream>
#include <functional>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

struct Monkey {
    std::vector<long long> items;
    char op;
    std::string arg;
    long long div;
    int toTrue, toFalse;
};

std::vector<long long> nums(const std::string& s) {
    std::vector<long long> out;
    for (size_t i = 0; i < s.size();) {
        if (isdigit((unsigned char)s[i])) {
            size_t j = i;
            while (j < s.size() && isdigit((unsigned char)s[j])) j++;
            out.push_back(std::stoll(s.substr(i, j - i)));
            i = j;
        } else i++;
    }
    return out;
}

long long run(const std::vector<Monkey>& monkeys, long long mod, int rounds, bool relief) {
    std::vector<std::vector<long long>> items;
    for (auto& m : monkeys) items.push_back(m.items);
    std::vector<long long> count(monkeys.size(), 0);
    for (int r = 0; r < rounds; r++)
        for (size_t i = 0; i < monkeys.size(); i++) {
            auto& m = monkeys[i];
            auto cur = std::move(items[i]);
            items[i].clear();
            count[i] += cur.size();
            for (long long w : cur) {
                long long v = m.arg == "old" ? w : std::stoll(m.arg);
                w = m.op == '*' ? w * v : w + v;
                w = relief ? w / 3 : w % mod;
                items[w % m.div == 0 ? m.toTrue : m.toFalse].push_back(w);
            }
        }
    std::sort(count.begin(), count.end(), std::greater<long long>());
    return count[0] * count[1];
}

int main(int argc, char** argv) {
    std::ifstream in(argc > 1 ? argv[1] : "input.txt");
    std::vector<Monkey> monkeys;
    long long mod = 1;
    std::string line;
    std::vector<std::string> block;
    auto flush = [&]() {
        if (block.size() < 6) { block.clear(); return; }
        Monkey m;
        m.items = nums(block[1]);
        std::istringstream ss(block[2].substr(block[2].find('=') + 1));
        std::string a, op;
        ss >> a >> op >> m.arg;
        m.op = op[0];
        m.div = nums(block[3])[0];
        m.toTrue = (int)nums(block[4])[0];
        m.toFalse = (int)nums(block[5])[0];
        mod *= m.div;
        monkeys.push_back(m);
        block.clear();
    };
    while (std::getline(in, line)) {
        if (line.empty()) flush();
        else block.push_back(line);
    }
    flush();
    std::cout << run(monkeys, mod, 20, true) << "\n" << run(monkeys, mod, 10000, false) << "\n";
}
