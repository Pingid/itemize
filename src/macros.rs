macro_rules! impl_with_tuples {
    ($callback:ident ! ($($args:tt)*)) => {
        $callback!(($($args)*) [T0:0]);
        $callback!(($($args)*) [T0:0, T1:1]);
        $callback!(($($args)*) [T0:0, T1:1, T2:2]);
        $callback!(($($args)*) [T0:0, T1:1, T2:2, T3:3]);
        $callback!(($($args)*) [T0:0, T1:1, T2:2, T3:3, T4:4]);
        $callback!(($($args)*) [T0:0, T1:1, T2:2, T3:3, T4:4, T5:5]);
        $callback!(($($args)*) [T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6]);
        $callback!(($($args)*) [T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6, T7:7]);
        $callback!(($($args)*) [T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6, T7:7, T8:8]);
        $callback!(($($args)*) [T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6, T7:7, T8:8, T9:9]);
        $callback!(($($args)*) [T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6, T7:7, T8:8, T9:9, T10:10]);
        $callback!(($($args)*) [T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6, T7:7, T8:8, T9:9, T10:10, T11:11]);
    };
}

pub(crate) use impl_with_tuples;

macro_rules! impl_with_collections {
    ($callback:ident ! ($($args:tt)*)) => {
        $callback!(($($args)*) Vec<T>);
        $callback!(($($args)*) std::collections::VecDeque<T>);
        $callback!(($($args)*) std::collections::BTreeSet<T>);
        $callback!(($($args)*) std::collections::LinkedList<T>);
        $callback!(($($args)*) std::collections::HashSet<T>);
        $callback!(($($args)*) std::collections::BinaryHeap<T>);
    };
}

pub(crate) use impl_with_collections;
