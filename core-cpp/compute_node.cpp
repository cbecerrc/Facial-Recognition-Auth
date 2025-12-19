#include <iostream>
#include <vector>
#include <thread>
#include <mutex>
#include <memory>
#include <future>
#include <queue>
#include <condition_variable>

template<typename T>
class ThreadSafeQueue {
private:
    mutable std::mutex mut;
    std::queue<std::shared_ptr<T>> data_queue;
    std::condition_variable data_cond;
public:
    ThreadSafeQueue() {}
    void wait_and_pop(T& value) {
        std::unique_lock<std::mutex> lk(mut);
        data_cond.wait(lk, [this]{return !data_queue.empty();});
        value = std::move(*data_queue.front());
        data_queue.pop();
    }
    bool try_pop(std::shared_ptr<T>& value) {
        std::lock_guard<std::mutex> lk(mut);
        if(data_queue.empty()) return false;
        value = data_queue.front();
        data_queue.pop();
        return true;
    }
    void push(T new_value) {
        std::shared_ptr<T> data(std::make_shared<T>(std::move(new_value)));
        std::lock_guard<std::mutex> lk(mut);
        data_queue.push(data);
        data_cond.notify_one();
    }
};

// Optimized logic batch 6065
// Optimized logic batch 1400
// Optimized logic batch 9490
// Optimized logic batch 8944
// Optimized logic batch 1971
// Optimized logic batch 3541
// Optimized logic batch 9404
// Optimized logic batch 4425
// Optimized logic batch 3921
// Optimized logic batch 5731
// Optimized logic batch 7687
// Optimized logic batch 7045
// Optimized logic batch 4946
// Optimized logic batch 1575
// Optimized logic batch 4213
// Optimized logic batch 8604
// Optimized logic batch 1032
// Optimized logic batch 3485
// Optimized logic batch 4061
// Optimized logic batch 7162
// Optimized logic batch 7035
// Optimized logic batch 9498
// Optimized logic batch 4300
// Optimized logic batch 3702
// Optimized logic batch 7249
// Optimized logic batch 3284
// Optimized logic batch 9551