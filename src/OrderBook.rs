
use std::cell::RefCell;
use std::rc::Rc;
use std::collections::BTreeMap;
use std::cmp::Reverse;
use std::collections::HashMap;


pub enum OrderType {
    GoodTillCancel,
    FillAndKill,
}
#[derive(Copy, Clone)]
pub enum Side {
    Buy,
    Sell,
}


type Price = f64;
type Quantity = i32;
type OrderId = u64;

pub struct LevelInfo {
    price: Price,
    quantity: Quantity,
}

pub type LevelInfos = Vec<LevelInfo>;

pub struct OrderbookLevelInfos {
    bids: LevelInfos,
    asks: LevelInfos,
}

impl OrderbookLevelInfos {
    pub fn new(bids: LevelInfos, asks: LevelInfos) -> Self {
        Self { bids, asks }
    }

    pub fn get_bids(&self) -> &LevelInfos {
        &self.bids
    }

    pub fn get_asks(&self) -> &LevelInfos {
        &self.asks
    }
}


pub struct Order {
    order_id: OrderId,
    order_type: OrderType,
    side: Side,
    price: Price,
    initial_quantity: Quantity,
    remaining_quantity: Quantity,
}

impl Order {
    pub fn new(order_id: OrderId, order_type: OrderType, side: Side, price: Price, quantity: Quantity) -> Self {
        Self {
            order_id,
            order_type,
            side,
            price,
            initial_quantity: quantity,
            remaining_quantity: quantity,
        }
    }

    pub fn get_order_id(&self) -> OrderId {
        self.order_id
    }
    pub fn get_order_type(&self) -> &OrderType {
        &self.order_type
    }
    pub fn get_side(&self) -> &Side {
        &self.side
    }
    pub fn get_price(&self) -> Price {
        self.price
    }
    pub fn get_quantity_initial(&self) -> Quantity {
        self.initial_quantity
    }
    pub fn get_quantity_remaining(&self) -> Quantity {
        self.remaining_quantity
    }
    pub fn get_quantity_filled(&self) -> Quantity {
        self.initial_quantity - self.remaining_quantity
    }


    pub fn fill_quantity(&mut self, quantity: Quantity) {
        if quantity > self.get_quantity_remaining() {
            panic!("Cannot fill more than the remaining quantity");
        }
        self.remaining_quantity -= quantity;
    }

}

type OrderPointer = Rc<RefCell<Order>>;
type OrderPointers = Vec<OrderId>;

pub struct OrderModify {
    order_id: OrderId,
    price: Price,
    quantity: Quantity,
    side: Side,
}

impl OrderModify {
    pub fn new(order_id: OrderId, price: Price, quantity: Quantity, side: Side) -> Self {
        Self {
            order_id,
            price,
            quantity,
            side,
        }
    }

    pub fn get_order_id(&self) -> OrderId {
        self.order_id
    }
    pub fn get_price(&self) -> Price {
        self.price
    }
    pub fn get_quantity(&self) -> Quantity {
        self.quantity
    }
    pub fn get_side(&self) -> Side {
        self.side
    }
    pub fn to_order_pointer(&self, order_type: OrderType) -> OrderPointer {
        Rc::new(RefCell::new(Order::new(
            self.order_id,
            order_type,
            self.side,
            self.price,
            self.quantity,
        )))
    }
}

pub struct TradeInfo {
    order_id: OrderId,
    price: Price,
    quantity: Quantity,
}

pub struct Trade {
    bid_trade_info: TradeInfo,
    ask_trade_info: TradeInfo,
}

impl Trade {
    pub fn new(bid_trade_info: TradeInfo, ask_trade_info: TradeInfo) -> Self {
        Self {
            bid_trade_info: bid_trade_info,
            ask_trade_info: ask_trade_info,
        }
    }

    pub fn get_bid_trade_info(&self) -> &TradeInfo {
        &self.bid_trade_info
    }

    pub fn get_ask_trade_info(&self) -> &TradeInfo {
        &self.ask_trade_info
    }
}


type Trades = Vec<Trade>;

struct OrderBook {
    orders: HashMap<OrderId, Rc<RefCell<Order>>>,
    trades: Trades,
    bids: BTreeMap<Reverse<Price>, Vec<OrderId>>,
    asks: BTreeMap<Price, Vec<OrderId>>,
}

impl OrderBook {
    fn new() -> Self {
        Self {
            orders: HashMap::new(),
            trades: Vec::new(),
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }     

    fn canMatch(&self, incoming_order: &Order) -> bool {
        match incoming_order.get_side() {
            Side::Buy => {
                if let Some((&best_ask_price, _)) = self.asks.iter().next() {
                    return incoming_order.get_price() >= best_ask_price;
                }
            }
            Side::Sell => {
                if let Some((&Reverse(best_bid_price), _)) = self.bids.iter().next() {
                    return incoming_order.get_price() <= best_bid_price;
                }
            }
        }
        false
    }


    
}



fn main() {
    println!("Hello, world!");
}
